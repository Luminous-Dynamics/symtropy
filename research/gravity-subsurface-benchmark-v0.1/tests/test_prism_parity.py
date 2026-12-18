"""Independent numerical volume-quadrature tests for the rectangular-prism kernel."""
import math
import random
import unittest

G = 6.67430e-11


def _lr(a, b, c):
    q = math.hypot(a, c)
    r = math.hypot(q, b)
    if q == 0.0:
        if b > 0:
            return math.log(2*b)
        raise ValueError("singular vertex")
    return math.log(r+b) if b >= 0 else 2*math.log(q)-math.log(r-b)


def prism_exact(bounds, point):
    w,e,s,n,b,t,rho = bounds
    x0,y0,z0 = point
    sums=[0.0,0.0,0.0]
    for i,x in enumerate((w-x0,e-x0)):
      for j,y in enumerate((s-y0,n-y0)):
       for k,z in enumerate((b-z0,t-z0)):
        r=math.hypot(math.hypot(x,y),z)
        if r == 0: raise ValueError("singular vertex")
        fe=(y*_lr(x,z,y) if y else 0)+(z*_lr(x,y,z) if z else 0)-(x*math.atan((y/r)*(z/x)) if x else 0)
        fn=(z*_lr(y,x,z) if z else 0)+(x*_lr(y,z,x) if x else 0)-(y*math.atan((x/r)*(z/y)) if y else 0)
        fu=(x*_lr(x,y,z) if x else 0)+(y*_lr(y,x,z) if y else 0)-(z*math.atan((x/r)*(y/z)) if z else 0)
        sign=1 if (i+j+k)%2==0 else -1
        for q,v in enumerate((fe,fn,fu)): sums[q]+=sign*v
    scale=G*rho*1e5
    return scale*sums[0],scale*sums[1],-scale*sums[2]


def gauss_legendre(n):
    nodes=[0.0]*n; weights=[0.0]*n
    m=(n+1)//2
    for i in range(m):
        z=math.cos(math.pi*(i+0.75)/(n+0.5))
        for _ in range(100):
            p1,p2=1.0,0.0
            for j in range(1,n+1):
                p3=p2; p2=p1
                p1=((2*j-1)*z*p2-(j-1)*p3)/j
            pp=n*(z*p1-p2)/(z*z-1)
            zn=z-p1/pp
            if abs(zn-z)<2e-15: z=zn; break
            z=zn
        weight=2/((1-z*z)*pp*pp)
        nodes[i],nodes[n-1-i]=-z,z
        weights[i]=weights[n-1-i]=weight
    return nodes,weights


NODES,WEIGHTS=gauss_legendre(24)


def prism_quadrature(bounds, point):
    w,e,s,n,b,t,rho=bounds
    x0,y0,z0=point
    acc=[0.0,0.0,0.0]
    for i,xi in enumerate(NODES):
      x=(w+e)/2+(e-w)*xi/2; wx=WEIGHTS[i]*(e-w)/2
      for j,yj in enumerate(NODES):
       y=(s+n)/2+(n-s)*yj/2; wy=WEIGHTS[j]*(n-s)/2
       for k,zk in enumerate(NODES):
        z=(b+t)/2+(t-b)*zk/2; wz=WEIGHTS[k]*(t-b)/2
        dx,dy,dz=x-x0,y-y0,z-z0
        r2=dx*dx+dy*dy+dz*dz
        inv=1/(r2*math.sqrt(r2))
        q=G*rho*wx*wy*wz*inv
        acc[0]+=q*dx; acc[1]+=q*dy; acc[2]+=q*dz
    return acc[0]*1e5,acc[1]*1e5,-acc[2]*1e5


class PrismParityTests(unittest.TestCase):
    def assert_vector_close(self,a,b,tol=2e-8):
        for x,y in zip(a,b): self.assertLessEqual(abs(x-y),tol,(x,y))

    def test_centre_reference(self):
        p=(-100.,100.,-150.,150.,-1000.,-100.,2670.)
        self.assert_vector_close(prism_exact(p,(0.,0.,0.)),(0.,0.,6.699061667),2e-8)

    def test_quadrature_reference_points(self):
        p=(-100.,100.,-150.,150.,-1000.,-100.,2670.)
        for point in [(50.,40.,0.),(350.,-200.,30.),(-50.,-20.,100.),(0.,0.,250.),(220.,190.,80.)]:
            with self.subTest(point=point):
                self.assert_vector_close(prism_exact(p,point),prism_quadrature(p,point),5e-8)

    def test_randomized_external_points(self):
        rng=random.Random(8128)
        for i in range(12):
            w,s=rng.uniform(-250,-80),rng.uniform(-220,-90)
            e,n=w+rng.uniform(100,360),s+rng.uniform(120,400)
            top=-rng.uniform(60,250); bottom=top-rng.uniform(250,1300)
            rho=rng.uniform(300,3200); p=(w,e,s,n,bottom,top,rho)
            point=(rng.uniform(-700,700),rng.uniform(-700,700),rng.uniform(-20,250))
            with self.subTest(case=i):
                self.assert_vector_close(prism_exact(p,point),prism_quadrature(p,point),1.5e-7)

    def test_horizontal_reflection_and_density_scaling(self):
        p=(-100.,100.,-150.,150.,-1000.,-100.,2670.)
        a=prism_exact(p,(50.,40.,0.)); b=prism_exact(p,(-50.,40.,0.))
        self.assertAlmostEqual(a[0],-b[0],places=12)
        self.assertAlmostEqual(a[1],b[1],places=12)
        self.assertAlmostEqual(a[2],b[2],places=12)
        p2=p[:-1]+(2*p[-1],)
        for x,y in zip(prism_exact(p2,(50.,40.,0.)),a):
            self.assertAlmostEqual(x,2*y,places=12)

    def test_adjacent_prisms_superpose(self):
        left=(-100.,0.,-150.,150.,-1000.,-100.,2670.)
        right=(0.,100.,-150.,150.,-1000.,-100.,2670.)
        whole=(-100.,100.,-150.,150.,-1000.,-100.,2670.)
        point=(250.,210.,50.)
        a,b,c=prism_exact(left,point),prism_exact(right,point),prism_exact(whole,point)
        self.assert_vector_close(tuple(x+y for x,y in zip(a,b)),c,1e-11)


if __name__ == "__main__":
    unittest.main()
