#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <vector>

struct V2 { double x{}, y{}; };
struct Cov { double xx{}, xy{}, yy{}; };
struct Mode { std::uint64_t identity{}; double prior{}; V2 mean{}; Cov covariance{}; };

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
    std::uint64_t state;
    bool ready=false;
    double spare{};
    explicit NormalRng(std::uint64_t seed):state(seed){}
    double normal() {
        if(ready){ready=false;return spare;}
        double u=std::max(uniform01(state),1.0e-15),v=uniform01(state);
        double r=std::sqrt(-2.0*std::log(u)),a=6.2831853071795864769*v;
        spare=r*std::sin(a);ready=true;return r*std::cos(a);
    }
};
static V2 sample(const Mode&m,NormalRng&r) {
    double z1=r.normal(),z2=r.normal();
    double sx=std::sqrt(m.covariance.xx);
    double l21=m.covariance.xy/sx;
    double sy=std::sqrt(m.covariance.yy-l21*l21);
    return {m.mean.x+sx*z1,m.mean.y+l21*z1+sy*z2};
}
static double mahalanobis2(V2 r,const Mode&m) {
    double x=r.x-m.mean.x,y=r.y-m.mean.y;
    double det=m.covariance.xx*m.covariance.yy-m.covariance.xy*m.covariance.xy;
    return (m.covariance.yy*x*x-2*m.covariance.xy*x*y+m.covariance.xx*y*y)/det;
}
static double log_density(const V2&r,const Mode&m) {
    double det=m.covariance.xx*m.covariance.yy-m.covariance.xy*m.covariance.xy;
    return std::log(m.prior)-std::log(6.2831853071795864769)
        -0.5*std::log(det)-0.5*mahalanobis2(r,m);
}
static double mixture_score(const V2&r,const std::vector<Mode>&modes) {
    double maxlog=-INFINITY;
    for(const auto&m:modes)maxlog=std::max(maxlog,log_density(r,m));
    double sum=0.0;
    for(const auto&m:modes)sum+=std::exp(log_density(r,m)-maxlog);
    return -2.0*(maxlog+std::log(sum));
}
static double identity_posterior(const V2&r,std::uint64_t identity,const std::vector<Mode>&modes) {
    double maxlog=-INFINITY;
    for(const auto&m:modes)maxlog=std::max(maxlog,log_density(r,m));
    double all=0.0,own=0.0;
    for(const auto&m:modes){
        double p=std::exp(log_density(r,m)-maxlog);
        all+=p;
        if(m.identity==identity)own+=p;
    }
    return all>0.0?own/all:0.0;
}
static double quantile(std::vector<double>x,double alpha) {
    std::sort(x.begin(),x.end());
    std::size_t rank=static_cast<std::size_t>(std::ceil((x.size()+1)*(1.0-alpha)));
    if(rank>x.size())return INFINITY;
    return x[rank-1];
}

int main() {
    constexpr int fit_n=8192,score_n=8192,eval_n=32768;
    constexpr double alpha=0.01,identity_threshold=0.90;
    const std::array<std::vector<Mode>,2> configs{{
        {
            {11,0.5,{-2.0,0.0},{0.04,0.0,0.04}},
            {22,0.5,{2.0,0.0},{0.04,0.0,0.04}}
        },
        {
            {11,0.65,{-2.5,0.0},{0.06,0.01,0.04}},
            {22,0.25,{1.8,0.6},{0.04,-0.005,0.06}},
            {33,0.10,{0.1,-2.4},{0.08,0.0,0.05}}
        }
    }};

    std::cout<<std::setprecision(12)
      <<"scenario,modes,fit_samples,score_samples,eval_samples,global_chi2_accept_true,"
      <<"mixture_accept_true,global_accept_impossible_midpoint,mixture_density_accept_midpoint,"
      <<"mixture_identity_accept_midpoint,conformal_threshold,wrong_identity_accept_fraction\n";

    for(std::size_t ci=0;ci<configs.size();++ci){
        const auto&modes=configs[ci];
        NormalRng fit_rng(0x4c4e525f4d495846ULL+ci*101);
        NormalRng score_rng(0x4c4e525f4d495853ULL+ci*103);
        NormalRng eval_rng(0x4c4e525f4d495845ULL+ci*107);

        std::vector<V2> fit;fit.reserve(fit_n);
        for(int i=0;i<fit_n;++i){
            double u=uniform01(fit_rng.state);
            std::size_t k=0;double cum=modes[0].prior;
            while(k+1<modes.size()&&u>cum){++k;cum+=modes[k].prior;}
            fit.push_back(sample(modes[k],fit_rng));
        }

        V2 mean{};
        for(auto x:fit){mean.x+=x.x;mean.y+=x.y;}
        mean.x/=fit.size();mean.y/=fit.size();
        Cov global_cov{};
        for(auto x:fit){
            double a=x.x-mean.x,b=x.y-mean.y;
            global_cov.xx+=a*a;global_cov.xy+=a*b;global_cov.yy+=b*b;
        }
        global_cov.xx/=fit.size()-1;
        global_cov.xy/=fit.size()-1;
        global_cov.yy/=fit.size()-1;
        Mode global{0,1.0,mean,global_cov};

        std::vector<double> scores;scores.reserve(score_n);
        for(int i=0;i<score_n;++i){
            double u=uniform01(score_rng.state);
            std::size_t k=0;double cum=modes[0].prior;
            while(k+1<modes.size()&&u>cum){++k;cum+=modes[k].prior;}
            scores.push_back(mixture_score(sample(modes[k],score_rng),modes));
        }
        const double threshold=quantile(scores,alpha);

        std::uint64_t true_global=0,true_mix=0,mid_global=0,mid_density=0;
        std::uint64_t mid_identity=0,wrong_identity_accept=0,valid=0;
        for(int i=0;i<eval_n;++i){
            double u=uniform01(eval_rng.state);
            std::size_t k=0;double cum=modes[0].prior;
            while(k+1<modes.size()&&u>cum){++k;cum+=modes[k].prior;}
            const V2 residual=sample(modes[k],eval_rng);
            const std::uint64_t identity=modes[k].identity;
            ++valid;

            true_global+=mahalanobis2(residual,global)<=9.210340371976184;
            true_mix+=mixture_score(residual,modes)<=threshold
                && identity_posterior(residual,identity,modes)>=identity_threshold;
            const std::uint64_t wrong_id=modes[(k+1)%modes.size()].identity;
            wrong_identity_accept+=mixture_score(residual,modes)<=threshold
                && identity_posterior(residual,wrong_id,modes)>=identity_threshold;

            // Midpoint is deliberately associated with the first surface,
            // although it lies between distinct surface correspondence modes.
            const V2 midpoint{
                (modes[0].mean.x+modes[1].mean.x)*0.5,
                (modes[0].mean.y+modes[1].mean.y)*0.5
            };
            mid_global+=mahalanobis2(midpoint,global)<=9.210340371976184;
            mid_density+=mixture_score(midpoint,modes)<=threshold;
            mid_identity+=mixture_score(midpoint,modes)<=threshold
                && identity_posterior(midpoint,modes[0].identity,modes)>=identity_threshold;
        }

        std::cout<<(ci==0?"bimodal_symmetric":"trimodal_unequal")<<","
            <<modes.size()<<","<<fit_n<<","<<score_n<<","<<eval_n<<","
            <<static_cast<double>(true_global)/valid<<","
            <<static_cast<double>(true_mix)/valid<<","
            <<static_cast<double>(mid_global)/eval_n<<","
            <<static_cast<double>(mid_density)/eval_n<<","
            <<static_cast<double>(mid_identity)/eval_n<<","
            <<threshold<<","
            <<static_cast<double>(wrong_identity_accept)/valid<<"\n";
    }
}
