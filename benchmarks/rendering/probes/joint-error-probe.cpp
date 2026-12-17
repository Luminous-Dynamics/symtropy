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
struct Noise { double current{}, history{}, cross{}; };
struct Model { V2 mean{}; Cov covariance{}; };
struct Scenario {
    const char* name;
    double sigma_x, sigma_y, motion_rho;
    double mean_x, mean_y;
    double reported_covariance_scale;
    double reported_mean_scale;
    double observation_rho;
};

static V3 operator+(V3 a, V3 b) { return {a.r+b.r,a.g+b.g,a.b+b.b}; }
static V3 operator-(V3 a, V3 b) { return {a.r-b.r,a.g-b.g,a.b-b.b}; }
static V3 operator*(V3 a, double s) { return {a.r*s,a.g*s,a.b*s}; }
static V3 mix(V3 a,V3 b,double w) { return a*(1.0-w)+b*w; }
static double mse(V3 a,V3 b) {
    const double r=a.r-b.r,g=a.g-b.g,bv=a.b-b.b;
    return (r*r+g*g+bv*bv)/3.0;
}
static std::uint64_t splitmix64(std::uint64_t x) {
    x += 0x9e3779b97f4a7c15ULL;
    x = (x ^ (x >> 30U)) * 0xbf58476d1ce4e5b9ULL;
    x = (x ^ (x >> 27U)) * 0x94d049bb133111ebULL;
    return x ^ (x >> 31U);
}
static double uniform01(std::uint64_t &state) {
    state = splitmix64(state);
    return (static_cast<double>(state >> 11U) + 0.5) * (1.0/9007199254740992.0);
}
struct NormalRng {
    std::uint64_t state;
    bool spare_ready{false};
    double spare{};
    explicit NormalRng(std::uint64_t seed):state(seed){}
    double normal() {
        if (spare_ready) { spare_ready=false; return spare; }
        const double u1=std::max(uniform01(state),1.0e-15);
        const double u2=uniform01(state);
        const double radius=std::sqrt(-2.0*std::log(u1));
        constexpr double tau=6.283185307179586476925286766559;
        const double angle=tau*u2;
        spare=radius*std::sin(angle);
        spare_ready=true;
        return radius*std::cos(angle);
    }
};
static V2 sample_motion_error(const Scenario&s,NormalRng&rng) {
    const double z1=rng.normal(),z2=rng.normal();
    return {s.mean_x+s.sigma_x*z1,
            s.mean_y+s.sigma_y*(s.motion_rho*z1+std::sqrt(1.0-s.motion_rho*s.motion_rho)*z2)};
}
static V3 signal(double x,double y) {
    constexpr double tau=6.283185307179586476925286766559;
    const double u=x/64.0,v=y/32.0;
    return {
        0.45+0.20*std::sin(tau*8.0*u+0.4)*std::cos(tau*5.0*v),
        0.42+0.22*std::sin(tau*3.0*u+tau*9.0*v+0.2),
        0.35+0.18*std::cos(tau*11.0*u-0.3)*std::sin(tau*4.0*v+0.6)
    };
}
static std::pair<V3,V3> gradient(const V3 &center,double x,double y) {
    constexpr double h=0.125;
    const V3 gx=(signal(x+h,y)-signal(x-h,y))*(0.5/h);
    const V3 gy=(signal(x,y+h)-signal(x,y-h))*(0.5/h);
    (void)center;
    return {gx,gy};
}
static double projected_motion_variance(const V3 &gx,const V3 &gy,Cov c) {
    const std::array<double,3> x{gx.r,gx.g,gx.b},y{gy.r,gy.g,gy.b};
    double sum=0.0;
    for (int i=0;i<3;++i)
        sum += c.xx*x[i]*x[i]+2.0*c.xy*x[i]*y[i]+c.yy*y[i]*y[i];
    return std::max(0.0,sum/3.0);
}
static double bias_squared(const V3 &gx,const V3 &gy,V2 mu) {
    const std::array<double,3> x{gx.r,gx.g,gx.b},y{gy.r,gy.g,gy.b};
    double sum=0.0;
    for(int i=0;i<3;++i) { const double b=x[i]*mu.x+y[i]*mu.y; sum+=b*b; }
    return sum/3.0;
}
static double mahalanobis2(V2 e,Model m) {
    const double x=e.x-m.mean.x,y=e.y-m.mean.y;
    const double det=m.covariance.xx*m.covariance.yy-m.covariance.xy*m.covariance.xy;
    if(!(det>1.0e-30)) return INFINITY;
    const double v=(m.covariance.yy*x*x-2.0*m.covariance.xy*x*y+m.covariance.xx*y*y)/det;
    return std::max(0.0,v);
}
static Model fit_model(const std::vector<V2>& samples) {
    Model m{};
    for(const auto&s:samples){m.mean.x+=s.x;m.mean.y+=s.y;}
    const double n=static_cast<double>(samples.size());
    m.mean.x/=n;m.mean.y/=n;
    for(const auto&s:samples){const double x=s.x-m.mean.x,y=s.y-m.mean.y;m.covariance.xx+=x*x;m.covariance.xy+=x*y;m.covariance.yy+=y*y;}
    const double d=n-1.0;
    m.covariance.xx/=d;m.covariance.xy/=d;m.covariance.yy/=d;
    return m;
}
static double history_weight(Model model,const Noise&noise,const V3&gx,const V3&gy,
                             V2 measured_residual,double limit,double maximum) {
    const double d2=mahalanobis2(measured_residual,model);
    if(!std::isfinite(d2)||d2>limit)return 0.0;
    const double vm=projected_motion_variance(gx,gy,model.covariance);
    const double vb=bias_squared(gx,gy,model.mean);
    const double numerator=noise.current-noise.cross;
    const double denominator=noise.current+noise.history+vm+vb-2.0*noise.cross;
    if(!std::isfinite(denominator)||denominator<=1.0e-20)return 0.0;
    return std::clamp(numerator/denominator,0.0,maximum);
}
static double naive_history_weight(Cov cov,const Noise&noise,const V3&gx,const V3&gy,double maxw) {
    const double vm=projected_motion_variance(gx,gy,cov);
    const double denom=noise.current+noise.history+vm;
    if(!(denom>0.0))return 0.0;
    return std::clamp(noise.current/denom,0.0,maxw);
}
static double quantile_coverage(const std::vector<double>&d2,double threshold) {
    const auto n=static_cast<std::uint64_t>(std::count_if(d2.begin(),d2.end(),[&](double x){return x<=threshold;}));
    return static_cast<double>(n)/static_cast<double>(d2.size());
}

int main() {
#ifndef LNR_EPISODES
#define LNR_EPISODES 256
#endif
#ifndef LNR_CALIBRATION_SAMPLES
#define LNR_CALIBRATION_SAMPLES 8192
#endif
    constexpr int width=64,height=32,episodes=LNR_EPISODES;
    constexpr double q=0.03*0.03,fixed_weight=0.72,max_history_weight=0.90;
    constexpr double mahalanobis_limit=9.210340371976184;
    const std::array<Scenario,9> scenarios{{
        {"isotropic_low",0.08,0.08,0.0,0.0,0.0,1.0,0.0,0.0},
        {"anisotropic_horizontal",0.34,0.055,0.15,0.0,0.0,1.0,0.0,0.0},
        {"anisotropic_vertical",0.055,0.34,-0.2,0.0,0.0,1.0,0.0,0.0},
        {"correlated_diagonal",0.28,0.22,0.82,0.0,0.0,1.0,0.0,0.0},
        {"underreported_covariance",0.42,0.30,0.45,0.0,0.0,0.22,0.0,0.0},
        {"overreported_covariance",0.12,0.18,0.20,0.0,0.0,4.0,0.0,0.0},
        {"systematic_mean_bias",0.16,0.12,0.25,0.20,-0.12,1.0,0.0,0.0},
        {"positive_temporal_noise_correlation",0.16,0.12,0.25,0.0,0.0,1.0,0.0,0.65},
        {"negative_temporal_noise_correlation",0.16,0.12,0.25,0.0,0.0,1.0,0.0,-0.45}
    }};
    std::cout<<std::setprecision(12)
      <<"scenario,episodes,calibration_samples,current_mse,fixed_072_mse,naive_independent_mse,hard_gate_mse,joint_calibrated_mse,joint_relative_reduction_vs_fixed,ci95_low,ci95_high,raw_nees_coverage_95,calibrated_nees_coverage_95,calibrated_nees_coverage_99,mean_joint_history_weight,joint_rejection_fraction,covariance_trace_ratio_calibrated_to_true\n";

    for(std::size_t si=0;si<scenarios.size();++si) {
        const Scenario&s=scenarios[si];
        const Cov true_cov={s.sigma_x*s.sigma_x,s.motion_rho*s.sigma_x*s.sigma_y,s.sigma_y*s.sigma_y};
        const Cov declared_cov={true_cov.xx*s.reported_covariance_scale,true_cov.xy*s.reported_covariance_scale,true_cov.yy*s.reported_covariance_scale};
        NormalRng calib_rng(0x4c4e525f43414c49ULL^(static_cast<std::uint64_t>(si+1)*0x9e3779b97f4a7c15ULL));
        std::vector<V2> calibration_samples;calibration_samples.reserve(LNR_CALIBRATION_SAMPLES);
        for(int i=0;i<LNR_CALIBRATION_SAMPLES;++i)calibration_samples.push_back(sample_motion_error(s,calib_rng));
        const Model calibrated=fit_model(calibration_samples);
        std::vector<double> raw_nees,calibrated_nees;
        const Model raw{V2{s.mean_x*s.reported_mean_scale,s.mean_y*s.reported_mean_scale},declared_cov};
        NormalRng coverage_rng(0x4c4e525f56414c49ULL^(static_cast<std::uint64_t>(si+1)*0xbf58476d1ce4e5b9ULL));
        constexpr int coverage_samples=8192;
        for(int i=0;i<coverage_samples;++i){
            const auto r=sample_motion_error(s,coverage_rng);
            raw_nees.push_back(mahalanobis2(r,raw));
            calibrated_nees.push_back(mahalanobis2(r,calibrated));
        }
        NormalRng eval_rng(0x4c4e525f4556414cULL^(static_cast<std::uint64_t>(si+1)*0x94d049bb133111ebULL));
        std::vector<double> mse_current,mse_fixed,mse_naive,mse_hard,mse_joint;
        std::vector<double> paired;
        std::uint64_t total_rejected=0,total_pixels=0;long double history_weight_sum=0;
        for(int ep=0;ep<episodes;++ep){
            long double ec=0,ef=0,en=0,eh=0,ej=0;
            const std::uint64_t seed=(static_cast<std::uint64_t>(si+1)<<48U)^(static_cast<std::uint64_t>(ep+1)*0x9e3779b97f4a7c15ULL);
            NormalRng noise_rng(seed);
            for(int y=0;y<height;++y)for(int x=0;x<width;++x){
                const V2 error=sample_motion_error(s,eval_rng);
                const double px=static_cast<double>(x)+0.5,py=static_cast<double>(y)+0.5;
                const V3 truth=signal(px,py);
                const auto [gx,gy]=gradient(truth,px,py);
                const double c1=noise_rng.normal(),h1=s.observation_rho*c1+std::sqrt(1-s.observation_rho*s.observation_rho)*noise_rng.normal();
                const double c2=noise_rng.normal(),h2=s.observation_rho*c2+std::sqrt(1-s.observation_rho*s.observation_rho)*noise_rng.normal();
                const double c3=noise_rng.normal(),h3=s.observation_rho*c3+std::sqrt(1-s.observation_rho*s.observation_rho)*noise_rng.normal();
                const V3 current=truth+V3{0.03*c1,0.03*c2,0.03*c3};
                const V3 history=signal(px+error.x,py+error.y)+V3{0.03*h1,0.03*h2,0.03*h3};
                const V3 fixed=mix(current,history,fixed_weight);
                const bool hard_accept=std::hypot(error.x,error.y)<=0.25;
                const V3 hard=hard_accept?fixed:current;
                const double naive_w=naive_history_weight(declared_cov,Noise{q,q,0.0},gx,gy,max_history_weight);
                const V3 naive=mix(current,history,naive_w);
                const Noise actual_noise{q,q,s.observation_rho*q};
                const double joint_w=history_weight(calibrated,actual_noise,gx,gy,error,mahalanobis_limit,max_history_weight);
                const V3 joint=mix(current,history,joint_w);
                ec+=mse(current,truth);ef+=mse(fixed,truth);en+=mse(naive,truth);eh+=mse(hard,truth);ej+=mse(joint,truth);
                if(joint_w==0.0)++total_rejected;
                history_weight_sum+=joint_w;++total_pixels;
            }
            const double denom=static_cast<double>(width*height);
            const double mc=static_cast<double>(ec/denom),mf=static_cast<double>(ef/denom),mn=static_cast<double>(en/denom),mh=static_cast<double>(eh/denom),mj=static_cast<double>(ej/denom);
            mse_current.push_back(mc);mse_fixed.push_back(mf);mse_naive.push_back(mn);mse_hard.push_back(mh);mse_joint.push_back(mj);
            paired.push_back((mf-mj)/std::max(mf,1.0e-30));
        }
        auto mean=[](const std::vector<double>&v){return std::accumulate(v.begin(),v.end(),0.0)/static_cast<double>(v.size());};
        const double rel=mean(paired);long double ss=0;for(double v:paired){const long double d=v-rel;ss+=d*d;}
        const double se=std::sqrt(static_cast<double>(ss/(episodes-1)))/std::sqrt(static_cast<double>(episodes));
        const double ci_low=rel-1.96*se,ci_high=rel+1.96*se;
        const double trace_ratio=(calibrated.covariance.xx+calibrated.covariance.yy)/(true_cov.xx+true_cov.yy);
        std::cout<<s.name<<","<<episodes<<","<<LNR_CALIBRATION_SAMPLES<<","<<mean(mse_current)<<","<<mean(mse_fixed)<<","<<mean(mse_naive)<<","<<mean(mse_hard)<<","<<mean(mse_joint)<<","<<rel<<","<<ci_low<<","<<ci_high<<",";
        std::cout<<quantile_coverage(raw_nees,5.991464547107979)<<","<<quantile_coverage(calibrated_nees,5.991464547107979)<<","<<quantile_coverage(calibrated_nees,9.210340371976184)<<",";
        std::cout<<static_cast<double>(history_weight_sum/total_pixels)<<","<<static_cast<double>(total_rejected)/total_pixels<<","<<trace_ratio<<"\n";
    }
}
