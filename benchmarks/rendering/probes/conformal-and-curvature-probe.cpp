#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <string>
#include <vector>

struct V2 { double x{}, y{}; };
struct V3 { double r{}, g{}, b{}; };
struct Cov { double xx{}, xy{}, yy{}; };
struct H2 { double xx{}, xy{}, yy{}; };
struct Moments { double mean{}, variance{}; };
struct Scenario { const char* name; double sx, sy, rho; bool contaminated; };

static std::uint64_t splitmix(std::uint64_t& s) {
  s += 0x9e3779b97f4a7c15ULL;
  std::uint64_t z=s;
  z=(z^(z>>30U))*0xbf58476d1ce4e5b9ULL;
  z=(z^(z>>27U))*0x94d049bb133111ebULL;
  return z^(z>>31U);
}
static double uniform01(std::uint64_t& s) {
  return (static_cast<double>(splitmix(s)>>11U)+0.5)*(1.0/9007199254740992.0);
}
struct NormalRng {
  std::uint64_t state; bool spare_ready=false; double spare=0.0;
  explicit NormalRng(std::uint64_t seed):state(seed){}
  double normal(){
    if(spare_ready){spare_ready=false;return spare;}
    const double u1=std::max(uniform01(state),1.0e-15),u2=uniform01(state);
    const double r=std::sqrt(-2.0*std::log(u1)),a=6.2831853071795864769*u2;
    spare=r*std::sin(a);spare_ready=true;return r*std::cos(a);
  }
};
static V2 sample_residual(const Scenario&s,NormalRng&rng,bool* outlier=nullptr){
  const bool contaminated=s.contaminated && uniform01(rng.state)<0.05;
  if(outlier)*outlier=contaminated;
  const double scale=contaminated?5.0:1.0;
  const double a=rng.normal(),b=rng.normal();
  return {scale*s.sx*a,scale*s.sy*(s.rho*a+std::sqrt(1.0-s.rho*s.rho)*b)};
}
static Cov fit_cov(const std::vector<V2>&x,V2&mean){
  mean={};for(const auto&p:x){mean.x+=p.x;mean.y+=p.y;}
  mean.x/=x.size();mean.y/=x.size();
  Cov c{};for(const auto&p:x){const double a=p.x-mean.x,b=p.y-mean.y;c.xx+=a*a;c.xy+=a*b;c.yy+=b*b;}
  const double d=static_cast<double>(x.size()-1);c.xx/=d;c.xy/=d;c.yy/=d;return c;
}
static double mahalanobis(V2 r,V2 mu,Cov c){
  const double x=r.x-mu.x,y=r.y-mu.y,det=c.xx*c.yy-c.xy*c.xy;
  if(!(det>1.0e-30))return INFINITY;
  return std::max(0.0,(c.yy*x*x-2*c.xy*x*y+c.xx*y*y)/det);
}
static double quantile(std::vector<double> values,double alpha){
  std::sort(values.begin(),values.end());
  const std::size_t rank=static_cast<std::size_t>(std::ceil((values.size()+1)*(1.0-alpha)));
  if(rank>values.size())return INFINITY;
  return values[rank-1];
}

static int run_conformal(){
#ifndef LNR_CONFORMAL_SAMPLES
#define LNR_CONFORMAL_SAMPLES 8192
#endif
  const std::array<Scenario,2> scenarios{{
    {"gaussian",0.22,0.12,0.35,false},
    {"five_percent_contamination",0.22,0.12,0.35,true}
  }};
  constexpr int fit_n=LNR_CONFORMAL_SAMPLES/2;
  constexpr int score_n=LNR_CONFORMAL_SAMPLES-fit_n;
  constexpr int eval_n=32768;
  constexpr double alpha=0.01,chi2_99=9.210340371976184;
  std::cout<<"conformal_scenario,fit_samples,score_samples,eval_samples,gaussian_chi2_threshold,conformal_threshold,gaussian_coverage,conformal_coverage,gaussian_contaminant_accept_fraction,conformal_contaminant_accept_fraction,conformal_rejection_fraction\n";
  for(std::size_t si=0;si<scenarios.size();++si){
    const auto&s=scenarios[si];
    NormalRng fit_rng(0x4c4e525f434f4e46ULL+si*101),score_rng(0x4c4e525f53434f52ULL+si*103),eval_rng(0x4c4e525f4556414cULL+si*107);
    std::vector<V2> fit;fit.reserve(fit_n);
    for(int i=0;i<fit_n;++i)fit.push_back(sample_residual(s,fit_rng));
    V2 mean{};const Cov covariance=fit_cov(fit,mean);
    std::vector<double> score;score.reserve(score_n);
    for(int i=0;i<score_n;++i)score.push_back(mahalanobis(sample_residual(s,score_rng),mean,covariance));
    const double threshold=quantile(score,alpha);
    std::uint64_t gaussian_inside=0,conformal_inside=0,outliers=0,gaussian_outlier_inside=0,conformal_outlier_inside=0;
    for(int i=0;i<eval_n;++i){
      bool outlier=false;const auto r=sample_residual(s,eval_rng,&outlier);
      const double d2=mahalanobis(r,mean,covariance);
      const bool g=d2<=chi2_99,c=d2<=threshold;
      gaussian_inside+=g?1U:0U;conformal_inside+=c?1U:0U;
      if(outlier){++outliers;gaussian_outlier_inside+=g?1U:0U;conformal_outlier_inside+=c?1U:0U;}
    }
    const double eval=static_cast<double>(eval_n),nout=static_cast<double>(outliers);
    std::cout<<s.name<<","<<fit_n<<","<<score_n<<","<<eval_n<<","<<chi2_99<<","<<threshold<<",";
    std::cout<<gaussian_inside/eval<<","<<conformal_inside/eval<<",";
    std::cout<<(nout?gaussian_outlier_inside/nout:0.0)<<","<<(nout?conformal_outlier_inside/nout:0.0)<<",";
    std::cout<<1.0-conformal_inside/eval<<"\n";
  }
  return 0;
}

static double dot(V2 a,V2 b){return a.x*b.x+a.y*b.y;}
static double projected_variance(V2 g,Cov c){return c.xx*g.x*g.x+2*c.xy*g.x*g.y+c.yy*g.y*g.y;}
static Moments second_order(V2 g,H2 h,V2 mu,Cov c){
  const V2 hmu{h.xx*mu.x+h.xy*mu.y,h.xy*mu.x+h.yy*mu.y};
  const V2 geff{g.x+hmu.x,g.y+hmu.y};
  const double tr_hs=h.xx*c.xx+2*h.xy*c.xy+h.yy*c.yy;
  const double mean=dot(g,mu)+0.5*(tr_hs+dot(mu,hmu));
  const double a=h.xx*c.xx+h.xy*c.xy;
  const double b=h.xx*c.xy+h.xy*c.yy;
  const double cc=h.xy*c.xx+h.yy*c.xy;
  const double d=h.xy*c.xy+h.yy*c.yy;
  const double curvature_var=0.5*(a*a+2*b*cc+d*d);
  return {mean,projected_variance(geff,c)+curvature_var};
}
static double first_order_weight(V2 g,V2 mu,Cov c,double q,double cross,double maxw){
  const double bias=dot(g,mu);
  const double vm=projected_variance(g,c);
  const double den=q+q+vm+bias*bias-2*cross;
  return den>0?std::clamp((q-cross)/den,0.0,maxw):0.0;
}
static double second_order_weight(V2 g,H2 h,V2 mu,Cov c,double q,double cross,double maxw){
  const auto m=second_order(g,h,mu,c);
  const double den=q+q+m.variance+m.mean*m.mean-2*cross;
  return den>0?std::clamp((q-cross)/den,0.0,maxw):0.0;
}
static int run_curvature(){
#ifndef LNR_CURVATURE_SAMPLES
#define LNR_CURVATURE_SAMPLES 500000
#endif
  struct CurvatureScenario{const char* name;V2 g;H2 h;V2 mu;Cov c;};
  const std::array<CurvatureScenario,3> scenarios{{
    {"gradient_dominated",{0.45,0.20},{0.15,0.03,-0.10},{0.04,-0.02},{0.04,0.006,0.0225}},
    {"curvature_dominated",{0.10,0.08},{3.0,0.40,2.2},{0.04,-0.02},{0.04,0.006,0.0225}},
    {"mixed_anisotropic",{0.30,-0.25},{1.8,-0.75,2.7},{0.08,-0.04},{0.09,-0.035,0.025}}
  }};
  constexpr double q=0.0025,cross=0.0007,fixed=0.72,maxw=0.90;
  std::cout<<"curvature_scenario,samples,current_mse,fixed_072_mse,first_order_mse,second_order_mse,empirical_moments_opt_mse,first_order_weight,second_order_weight,empirical_moments_weight,predicted_second_order_bias,predicted_second_order_variance\n";
  for(std::size_t si=0;si<scenarios.size();++si){
    const auto&s=scenarios[si];
    const auto m=second_order(s.g,s.h,s.mu,s.c);
    const double w1=first_order_weight(s.g,s.mu,s.c,q,cross,maxw);
    const double w2=second_order_weight(s.g,s.h,s.mu,s.c,q,cross,maxw);
    NormalRng rng(0x4c4e525f43555256ULL+si*211);
    long double sum_x=0,sum_h=0,sum_x2=0,sum_h2=0,sum_xh=0;
    long double mse_current=0,mse_fixed=0,mse_first=0,mse_second=0;
    for(int i=0;i<LNR_CURVATURE_SAMPLES;++i){
      const double z1=rng.normal(),z2=rng.normal();
      const V2 eps{std::sqrt(s.c.xx)*z1,
        (s.c.xy/std::sqrt(s.c.xx))*z1+std::sqrt(s.c.yy-s.c.xy*s.c.xy/s.c.xx)*z2};
      const V2 delta{s.mu.x+eps.x,s.mu.y+eps.y};
      const double history=dot(s.g,delta)+0.5*(s.h.xx*delta.x*delta.x+2*s.h.xy*delta.x*delta.y+s.h.yy*delta.y*delta.y);
      const double ec=std::sqrt(q)*rng.normal();
      const double eh=(cross/q)*ec+std::sqrt(q-cross*cross/q)*rng.normal();
      const double current=ec;
      const double hist=history+eh;
      const double efixed=(1-fixed)*current+fixed*hist;
      const double efirst=(1-w1)*current+w1*hist;
      const double esecond=(1-w2)*current+w2*hist;
      mse_current+=current*current;mse_fixed+=efixed*efixed;mse_first+=efirst*efirst;mse_second+=esecond*esecond;
      sum_x+=ec;sum_h+=hist;sum_x2+=ec*ec;sum_h2+=hist*hist;sum_xh+=ec*hist;
    }
    const double n=static_cast<double>(LNR_CURVATURE_SAMPLES);
    const double vc=static_cast<double>((sum_x2-sum_x*sum_x/n)/n);
    const double vh=static_cast<double>((sum_h2-sum_h*sum_h/n)/n);
    const double cxy=static_cast<double>((sum_xh-sum_x*sum_h/n)/n);
    const double mu_h=static_cast<double>(sum_h/n);
    const double den=vc+vh+mu_h*mu_h-2*cxy;
    const double wemp=den>0?std::clamp((vc-cxy)/den,0.0,maxw):0.0;
    long double mse_emp=0;
    NormalRng rng2(0x4c4e525f43555256ULL+si*211);
    for(int i=0;i<LNR_CURVATURE_SAMPLES;++i){
      const double z1=rng2.normal(),z2=rng2.normal();
      const V2 eps{std::sqrt(s.c.xx)*z1,
        (s.c.xy/std::sqrt(s.c.xx))*z1+std::sqrt(s.c.yy-s.c.xy*s.c.xy/s.c.xx)*z2};
      const V2 delta{s.mu.x+eps.x,s.mu.y+eps.y};
      const double hist=dot(s.g,delta)+0.5*(s.h.xx*delta.x*delta.x+2*s.h.xy*delta.x*delta.y+s.h.yy*delta.y*delta.y);
      const double ec=std::sqrt(q)*rng2.normal();
      const double eh=(cross/q)*ec+std::sqrt(q-cross*cross/q)*rng2.normal();
      const double e=(1-wemp)*ec+wemp*(hist+eh);
      mse_emp+=e*e;
    }
    std::cout<<s.name<<","<<LNR_CURVATURE_SAMPLES<<","<<static_cast<double>(mse_current/n)<<","<<static_cast<double>(mse_fixed/n)<<","<<static_cast<double>(mse_first/n)<<","<<static_cast<double>(mse_second/n)<<","<<static_cast<double>(mse_emp/n)<<","<<w1<<","<<w2<<","<<wemp<<","<<m.mean<<","<<m.variance<<"\n";
  }
  return 0;
}

int main(){
  std::cout<<"# conformal residual calibration\n";
  if(run_conformal()!=0)return 1;
  std::cout<<"# second-order curvature propagation\n";
  if(run_curvature()!=0)return 2;
  return 0;
}
