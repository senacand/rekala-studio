# SPDX-License-Identifier: MPL-2.0
"""An original six-bar loop. Instruments and meters share one timeline."""
from math import pi
import wave
import numpy as np
from score import beat

BPM=120
TICKS=beat(24,BPM)
RATE=48000
TAU=pi*2


def compose(path):
    rng=np.random.default_rng(1901)
    mix=np.zeros((RATE*TICKS//60,2))
    def time(duration):
        return np.arange(int(duration*RATE))/RATE

    def hit(b,phrase,pan=0):
        start=beat(b,BPM)*RATE//60
        src=phrase[max(0,-start):len(mix)-start]
        if len(src):
            mix[max(start,0):max(start,0)+len(src)]+=src[:,None]*np.sqrt([1-pan,1+pan])

    def hz(n):
        return 440*2**((n-69)/12)

    def mallet(n,decay=.23):
        t=time(1.4)
        a=TAU*hz(n)*t
        return (np.sin(a+.34*np.sin(2*a)*np.exp(-12*t))+.22*np.sin(4.012*a)*np.exp(-16*t)
                +.12*np.sin(2.004*a))*np.exp(-t/decay)*(1-np.exp(-t*800))

    def chord(n):
        t=time(2.4)
        a=TAU*hz(n)*t
        return (np.sin(a+.61*np.exp(-6*t)*np.sin(a*1.998))+.3*np.sin(a*1.004)+.06*np.sin(3*a))*(
            1-np.exp(-t*240))*np.exp(-t*2.65)

    def bass(n,d):
        t=time(d)
        p=TAU*(hz(n)*t+.042*(1-np.exp(-144*t)))
        return np.tanh(1.18*np.sin(p)+.29*np.sin(2*p)+.11*np.sin(3*p))*np.exp(-2.9*t)*(
            1-np.exp(-t*185))*np.clip((d-t)*38,0,1)

    def noise(t):
        white=rng.normal(0,1,len(t))
        return np.diff(white,prepend=0)

    t=time(.5)
    kick=(np.sin(TAU*(51*t+1.65*(1-np.exp(-t*44))))*.94*np.exp(-10*t)+
          .12*noise(t)*np.exp(-350*t))
    snare=(.44*np.sin(TAU*(175*t+.14*(1-np.exp(-t*85))))*np.exp(-25*t)
           +rng.normal(0,.39,len(t))*np.exp(-21*t))
    for d in (.011,.026):
        snare+=np.roll(.14*noise(t)*np.exp(-48*t),int(RATE*d))
    hit(.96,.055*noise(t)*np.exp(-94*t))
    for b in range(1,23):
        if b in [2,3,10,18,21]:
            hit(b+.68,kick*.32)
        if (b!=15 and b<21 and b!=3) or b==22:
            hit(b,.71*kick)
        if b%2 and b>2:
            hit(b,.57*snare)
        for pos in (0,.27,.5,.78):
            if b<4 and pos!=.5:
                continue
            volume=.049 if pos==.5 else .018
            hat=noise(t)*np.exp(-t*(17 if b%2==0 and pos==.5 else 65))
            hit(b+pos,volume*hat,.36 if pos<.5 else -.32)
    for b in [3.5,7.5,15.5,21.5]:
        hit(b,.04*noise(t)*np.linspace(0,1,len(t))**2)
    # Fmaj9, Em7, Dm9, Cmaj9, Bbmaj9, Gm9 to C13.
    changes=[(41,[57,60,64,67]),(40,[55,59,62,67]),(38,[53,57,60,64]),
             (36,[52,55,59,62]),(34,[50,53,57,60]),(31,[50,53,57,58])]
    for index,(root,voices) in enumerate(changes):
        start=index*4
        for pos,amp in ((0,.078),(1.5,.055),(2.75,.062)):
            if index==0 and pos==0 or index==5 and pos>1.5:
                continue
            for j,note in enumerate(voices):
                hit(start+pos,amp*chord(note),-.53+j*.32)
        for pos,n,d in [(0,root,.43),(.75,root+12,.19),(1.5,root+7,.3),
                       (2,root,.42),(2.76,root+12,.16),(3.5,root+7,.18)]:
            if index==0 and pos<1 or index==5 and pos>1.5:
                continue
            hit(start+pos,.3*bass(n,d))
    phrase=[(1,72),(1.5,76),(2,79),(2.75,81),(3.52,79),
            (4,76),(4.75,71),(5.5,74),(6.26,76),(7.5,67),
            (8,72),(8.5,76),(9,81),(9.5,84),(10,81),(11.25,79),(11.53,76),
            (12,74),(12.5,76),(13.5,71),(14.25,67),(15.27,72),(15.5,74),
            (16,77),(16.5,81),(17,84),(17.75,89),(18.5,84),(19,81),
            (20,79),(20.75,77),(21,74),(21.52,72),(22,76)]
    for b,n in phrase:
        hit(b,.22*mallet(n),-.08)
        hit(b+.75,.049*mallet(n,.16),.53)
        hit(b+1.5,.024*mallet(n,.14),-.58)
    hit(22,.34*bass(36,.71))
    for n in [52,58,62,69]:
        hit(22,.084*chord(n))
    # A tiny stylus tick, an intake of filtered noise and a very low bed.
    hit(0,.072*mallet(60,.066))
    hit(0,.027*noise(t)*np.linspace(0,1,len(t))**1.8)
    hit(1,.19*noise(t)*np.exp(-180*t))
    mix+=rng.normal(0,.0025,mix.shape)
    mix=np.tanh(mix*1.39)*.725
    mix[-RATE//4:]*=np.linspace(1,0,RATE//4)[:,None]
    mix[:96]*=np.linspace(0,1,96)[:,None]
    with wave.open(str(path),'wb') as f:
        f.setparams((2,2,RATE,len(mix),'NONE',''))
        f.writeframes((mix*32767).round().astype("<i2").tobytes())
    # Measure the generated mix for the animated meter, once per project tick.
    mono=mix.mean(axis=1).reshape(TICKS,-1)
    return np.sqrt((mono**2).mean(1))
