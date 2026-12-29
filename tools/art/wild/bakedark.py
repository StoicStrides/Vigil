"""Makes the storms' pictures from the full renders. Light is squeezed (to the power .6) before it's rounded to 256 steps, so the dark parts, where every step shows, keep about three times as many. bakedark.py phone|laptop [names]"""
import numpy as np, cv2, sys, os, glob
what=sys.argv[1]; G=dict(sky=1.9,sea=1.7); tot=0
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..'); OUT=os.path.join(ROOT,'app/src/main/assets/storm/' if what=='phone' else 'windows/assets/storm/')
for f in sorted(glob.glob(os.environ.get('RAW','raw')+'/s*.npy')):
    p,n=os.path.basename(f)[:-4].split('_')
    if sys.argv[2:] and f'{p}_{n}' not in sys.argv[2:]: continue
    a=np.load(f)
    for j in range(3):
        v=a[...,j].astype(np.float32)
        if what=='phone': v=cv2.resize(v[180:1620],(4200,1200),interpolation=cv2.INTER_AREA)
        w=v.shape[1]; e=np.clip(np.minimum(np.arange(w),w-1-np.arange(w))/(w/36),0,1); e=e*e*(3-2*e); t=np.percentile(v,99); v=v*(.36/max(.02,t)) if p=='sky' else v*np.clip(.34/max(.02,t),.6,2.4)
        q=np.clip(1-np.exp(-np.maximum(v,0)*G[p]),0,1)**(1/2.2)*e; s=q**.6*255; b=np.clip(s+.5,0,255).astype(np.uint8); o=f'{OUT}{p}_{n}_{j}.webp'; cv2.imwrite(o,b,[cv2.IMWRITE_WEBP_QUALITY,int(os.environ.get('Q',98))]); tot+=os.path.getsize(o)
        r=(cv2.imread(o,0).astype(np.float32)/255)**(1/.6)*255; d=q*255; dark=(d>0)&(d<12); print(p,n,j,b.shape,os.path.getsize(o)//1024,'KB; furthest out in the dark',round(float(np.percentile(np.abs(r-d)[dark],99)),2),'steps',flush=True)
print('all',tot//1024,'KB')
