import numpy as np, cv2
A='../../../app/src/main/assets/storm/'; N=dict(whale='leviathan',ray='wraith',serpent='wyrm',crown='crown',strider='strider',antler='antler')
for p,g in (('storm',1.9),('sea',1.7)):
    for n,o in N.items():
        a=np.load(f'{p}_{n}.npy').astype(np.float32)[...,:3]; w=a.shape[1]; f=np.clip(np.minimum(np.arange(w),w-1-np.arange(w))/70,0,1); f=f*f*(3-2*f)
        for j in range(3):
            v=a[...,j]; t=np.percentile(v,99); v=v*(.36/max(.02,t)) if p=='storm' else v*np.clip(.34/max(.02,t),.6,2.4); q=np.clip(1-np.exp(-np.maximum(v,0)*g),0,1)**(1/2.2)*f; q=q*255+(np.random.default_rng(j).random(q.shape)-.5)*.9
            cv2.imwrite(f"{A}{'sky' if p=='storm' else 'sea'}_{o}_{j}.webp",np.clip(q+.5,0,255).astype(np.uint8),[cv2.IMWRITE_WEBP_QUALITY,86])
