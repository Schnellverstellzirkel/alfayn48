import bpy, numpy as np
for n in ['dog','human']:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=f'/home/amipo/workspace/Glass-of-water/cpr/models/{n}.glb')
    pts=[]
    for o in bpy.data.objects:
        if o.type=='MESH':
            for v in o.data.vertices: pts.append(tuple(o.matrix_world @ v.co))
    p=np.array(pts); lo,hi=p.min(0),p.max(0); print(n,'lo',lo.round(3),'hi',hi.round(3))
    for ax in range(3):
        L=hi[ax]-lo[ax]; a=p[p[:,ax]<lo[ax]+0.15*L]; b=p[p[:,ax]>hi[ax]-0.15*L]
        print(n,'axis',ax,'low-end maxz',a[:,2].max().round(3),'high-end maxz',b[:,2].max().round(3), 'low-end minz',a[:,2].min().round(3),'high-end minz',b[:,2].min().round(3))
