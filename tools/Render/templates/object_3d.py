# SPDX-License-Identifier: MPL-2.0
# mvstudio: {"kind":"3d","timeDependent":false,"description":"A rounded ring with a keyable radius, thickness and twist.","parameters":[{"id":"radius","label":"Radius","handle":"radius","min":0.1,"max":2,"default":0.43},{"id":"tube","label":"Tube radius","handle":"slider","min":0.005,"max":0.35,"default":0.095},{"id":"wave","label":"Ripple","handle":"slider","min":0,"max":0.8,"default":0.06}]}
"""Return local-space geometry. Set timeDependent to true if you use time. Position, scale, rotation, material tint,
camera visibility, depth testing and lighting are handled by the Studio.
"""
import math

def mesh(time, params):
    vertices=[]
    triangles=[]
    n,m=72,16
    for i in range(n):
        a=math.tau*i/n
        for j in range(m):
            b=math.tau*j/m
            r=params["radius"]+params["tube"]*math.cos(b)
            z=params["tube"]*math.sin(b)+params["wave"]*math.sin(3*a)
            vertices.append((math.cos(a)*r,math.sin(a)*r,z))
            ka=i*m+j;kb=((i+1)%n)*m+j
            kc=((i+1)%n)*m+(j+1)%m;kd=i*m+(j+1)%m
            triangles.extend([(ka,kb,kc),(ka,kc,kd)])
    return {"vertices":vertices,"triangles":triangles}
