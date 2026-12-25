from PIL import Image,ImageDraw,ImageFilter,ImageFont
import numpy as np
from scipy import ndimage
from pathlib import Path
import json,math,sys
D=Path(__file__).resolve().parent; C=384
# Layer pivot coordinates in original canvas, left-up origin.
# Interior cuts deliberately follow actual painted knee/shoulder gestures, not rectangles.
# drawOrder determines both ownership and overlap. Full torso is retained under all moving limbs.
specs={
 'front':{
  'head':(60,[(90,35),(295,35),(295,176),(277,200),(248,222),(230,229),(192,235),(155,229),(126,214),(101,194)],(193,220)),
  'hind-near':(10,[(126,264),(155,256),(163,278),(160,326),(147,335),(130,329)],(145,275)),
  'hind-far':(11,[(222,256),(250,255),(257,278),(245,333),(226,334),(218,310)],(235,274)),
  'fore-near':(40,[(142,246),(180,241),(190,272),(187,348),(145,354),(137,303)],(158,260)),
  'fore-far':(41,[(196,241),(234,246),(247,277),(231,354),(192,356),(191,294)],(223,260)),
  'torso':(30,[(133, 205), (248, 205), (260, 248), (252, 286), (234, 303), (207, 308), (180, 308), (151, 306), (129, 286)],(193,257)),
  'faceRect':(124,138,259,213),'eyes':[(149,165,20,22),(232,166,20,22)],'hat':(194,96,93,30,-5),'neck':(192,227,65,9,'front'),
  'glasses':[(149,165,25,22),(232,166,25,22)],'occluded':['tail']},
 'front-left':{
  'tail':(2,[(269,204),(278,177),(278,118),(290,85),(327,76),(333,117),(321,146),(323,183),(313,205),(288,225),(274,219)],(284,208)),
  'fore-far':(10,[(167,255),(203,259),(209,283),(198,329),(174,345),(157,334)],(181,264)),
  'hind-far':(11,[(214,257),(249,254),(258,280),(244,316),(220,337),(199,334),(199,309)],(232,271)),
  'fore-near':(40,[(115,244),(160,244),(190,271),(182,317),(162,348),(131,355),(120,327),(137,308)],(142,268)),
  'hind-near':(41,[(250,244),(301,240),(320,284),(313,343),(273,344),(262,309),(251,289)],(279,269)),
  'torso':(30,[(104, 206), (181, 190), (245, 185), (280, 196), (301, 222), (309, 259), (293, 289), (257, 304), (214, 307), (165, 309), (125, 286)],(210,248)),
  'head':(60,[(47,42),(237,42),(242,145),(234,179),(218,210),(194,225),(169,232),(121,233),(85,225),(57,206),(47,182)],(157,215)),
  'faceRect':(73,139,198,215),'eyes':[(93,169,18,21),(171,170,20,22)],'hat':(151,98,90,31,-5),'neck':(150,229,67,10,'left'),
  'glasses':[(93,169,22,21),(171,170,24,22)],'occluded':[]},
 'left':{
  'tail':(2,[(270,224),(282,202),(296,174),(294,131),(308,95),(345,87),(351,120),(335,151),(340,186),(325,219),(307,236)],(298,217)),
  'fore-far':(10,[(148,265),(188,264),(201,290),(193,348),(159,352),(145,327)],(169,281)),
  'hind-far':(11,[(228,266),(265,260),(278,281),(261,325),(227,350),(215,332)],(250,281)),
  'fore-near':(40,[(100,240),(146,244),(177,276),(156,303),(112,345),(82,348),(78,326),(102,302),(113,275)],(128,269)),
  'hind-near':(41,[(253,247),(309,237),(328,275),(348,319),(346,351),(307,354),(297,316),(281,300),(267,291)],(293,270)),
  'torso':(30,[(93, 207), (160, 190), (193, 205), (259, 187), (296, 198), (315, 229), (321, 261), (302, 286), (254, 307), (194, 308), (150, 305), (110, 281), (96, 249)],(215,249)),
  'head':(60,[(29,54),(194,54),(209,153),(206,191),(190,212),(164,230),(132,241),(82,240),(46,221),(29,195)],(143,225)),
  'faceRect':(38,148,106,207),'eyes':[(85,175,15,21)],'hat':(127,109,71,30,-10),'neck':(145,235,59,9,'side'),
  'glasses':[(85,175,20,21)],'occluded':[]},
 'back-left':{
  'tail':(2,[(251,211),(270,184),(274,136),(282,107),(308,90),(332,92),(330,124),(313,150),(314,184),(304,214),(276,229)],(277,213)),
  'fore-far':(10,[(143,257),(187,263),(197,292),(191,342),(157,347),(145,323)],(170,281)),
  'hind-far':(11,[(214,261),(251,257),(271,290),(252,326),(233,346),(204,351),(200,330)],(229,280)),
  'fore-near':(40,[(107,239),(153,246),(160,275),(133,308),(111,335),(84,337),(81,319),(100,290),(110,276)],(125,271)),
  'hind-near':(41,[(257,247),(304,243),(315,279),(333,315),(326,347),(295,350),(286,324),(276,300),(257,286)],(290,270)),
  'torso':(30,[(102, 206), (164, 190), (234, 192), (278, 202), (298, 225), (310, 260), (304, 286), (267, 305), (212, 308), (153, 304), (107, 286)],(209,247)),
  'head':(60,[(46,50),(220,50),(231,147),(227,178),(211,206),(193,213),(164,224),(123,232),(81,221),(55,202),(48,174)],(142,219)),
  'faceRect':None,'eyes':[],'hat':(145,99,80,29,-5),'neck':(143,221,62,9,'back-left'),
  'glasses':[],'occluded':['face','eyelid']},
 'back':{
  'fore-near':(10,[(158,273),(185,271),(188,327),(171,332),(163,321)],(176,280)),
  'fore-far':(11,[(199,272),(222,272),(229,321),(211,333),(198,320)],(210,280)),
  'hind-near':(40,[(129,247),(178,246),(187,281),(177,350),(140,357),(124,330),(128,299)],(154,285)),
  'hind-far':(41,[(206,246),(252,247),(261,284),(248,351),(213,354),(202,316)],(226,285)),
  'torso':(30,[(133, 190), (191, 177), (246, 190), (260, 228), (261, 269), (244, 308), (212, 313), (170, 313), (137, 298), (122, 264)],(192,264)),
  'head':(60,[(94,41),(290,41),(289,180),(273,201),(251,218),(222,224),(192,229),(165,223),(138,216),(116,203),(95,184)],(192,217)),
  # The real back tail lies in front of rump and head; outline is part of its original ink.
  'tail':(64,[(175,226),(178,206),(167,175),(171,146),(181,123),(197,114),(211,116),(218,127),(211,139),(204,148),(197,171),(204,199),(211,221),(200,234),(181,235)],(191,226)),
  'faceRect':None,'eyes':[],'hat':(192,95,89,30,3),'neck':(192,223,64,9,'back'),
  'glasses':[],'occluded':['face','eyelid']},
 'sleep-left':{
  'torso':(30,[(176,198),(245,184),(295,190),(335,219),(348,269),(342,321),(309,350),(221,356),(184,342),(169,305)],(262,282)),
  'fore-far':(10,[(113,291),(159,287),(176,320),(158,345),(123,344),(111,324)],(139,315)),
  'fore-near':(40,[(76,296),(128,293),(145,316),(135,347),(79,347),(67,331)],(103,317)),
  'hind-near':(41,[(188,280),(236,277),(246,309),(230,340),(200,342),(186,329)],(224,303)),
  'tail':(50,[(204,306),(225,300),(245,310),(271,316),(302,307),(327,284),(338,295),(332,327),(303,348),(245,354),(212,341)],(311,303)),
  'head':(60,[(30,143),(214,131),(221,175),(225,208),(235,245),(230,275),(206,299),(177,315),(149,320),(111,317),(77,303),(57,276),(45,244),(38,210)],(181,299)),
  'faceRect':(91,245,205,303),'eyes':[],'hat':(122,197,78,26,-18),
  'neck':(202,294,56,8,'side'),'glasses':[(118,281,17,16),(187,261,18,17)],
  'occluded':['hind-far','eyelid'],'pose':'sleeping'}

}
body_names=['torso','head','fore-near','fore-far','hind-near','hind-far','tail']
def polygon(points):
 mask=Image.new('L',(C,C));ImageDraw.Draw(mask).polygon(points,fill=255);return np.asarray(mask)>0
def near_fill(a,bad,valid):
 # use nearest known ink pixel as matte, preventing magenta or white from appearing in motion.
 if not valid.any():return np.full_like(a,12)
 _,idx=ndimage.distance_transform_edt(~valid,return_indices=True);out=a.copy();out[bad]=a[idx[0][bad],idx[1][bad]];return out
def save_layer(img,path,name,bone,pivot,order,meta=None):
 img=img.convert('RGBA');bbox=img.getbbox()
 if bbox is None:return None
 xx,yy,x2,y2=bbox;fullpath=D/path;fullpath.parent.mkdir(parents=True,exist_ok=True);img.crop(bbox).save(fullpath)
 return dict(name=name,bone=bone,path=str(path),x=xx,y=yy,width=x2-xx,height=y2-yy,pivotX=pivot[0],pivotY=pivot[1],drawOrder=order,**(meta or {}))
def mask_rgba(rgb,alpha,m):
 out=np.zeros((C,C,4),np.uint8);out[:,:,:3]=rgb;out[:,:,3]=np.where(m,alpha,0);out[out[:,:,3]==0,:3]=0;return Image.fromarray(out,'RGBA')
def face_and_lid(view,source,spec):
 rect=spec['faceRect']
 if not rect:return source.copy(),None,None
 a=np.asarray(source).copy();x0,y0,x1,y1=rect
 area=np.zeros((C,C),bool);area[y0:y1,x0:x1]=True
 # Static face includes original pupils and muzzle. Head ink underneath is inpainted only there.
 face=mask_rgba(a[:,:,:3],a[:,:,3],area)
 valid=(a[:,:,3]>245)&~area&(a[:,:,:3].max(2)<75)
 full=near_fill(a[:,:,:3],area,valid)
 base=Image.fromarray(np.dstack([full,a[:,:,3]]).astype(np.uint8),'RGBA')
 # Closed lid overlays eye regions only, uses original black matte under face.
 lid=Image.new('RGBA',(C,C))
 for ex,ey,rx,ry in spec['eyes']:
  M=Image.new('L',(C,C));d=ImageDraw.Draw(M);d.ellipse((ex-rx-2,ey-ry-2,ex+rx+2,ey+ry+2),fill=255)
  mm=np.asarray(M)>0;lay=Image.fromarray(np.dstack([full,np.asarray(M)]).astype(np.uint8),'RGBA');lid.alpha_composite(lay)
  # short closed upper eyelid with gently rounded line, raster only
  pp=ImageDraw.Draw(lid); pts=[(ex+rx*.68*t,ey+3+5*(1-t*t)) for t in np.linspace(-1,1,24)]
  pp.line(pts,fill=(65,58,58,255),width=3)
 return base,face,lid
# Hand-illustrated accessories rendered as supersampled bitmap, not SVG.
K=4
def surface():return Image.new('RGBA',(C*K,C*K))
def point(p):return tuple(round(x*K) for x in p)
def pts(p):return [point(x) for x in p]
def shape(draw,poly,fill,outline='#221D22',w=1.6):
 draw.polygon(pts(poly),fill=fill);draw.line(pts(poly+[poly[0]]),fill=outline,width=round(w*K),joint='curve')
def line(draw,p,fill,w):draw.line(pts(p),fill=fill,width=round(w*K),joint='curve')
def ellipse(draw,box,fill,outline=None,w=1):draw.ellipse(tuple(round(x*K) for x in box),fill=fill,outline=outline,width=max(1,round(w*K)))
def B(p0,p1,p2,p3,n=32):
 return [tuple((1-t)**3*p0[i]+3*(1-t)**2*t*p1[i]+3*(1-t)*t*t*p2[i]+t**3*p3[i] for i in (0,1)) for t in np.linspace(0,1,n)]
def smooth_shape(draw,parts,fill,outline='#221D22',w=1.5):
 poly=[]
 for b in parts:poly.extend(B(*b))
 shape(draw,poly,fill,outline,w)
def finish(im):return im.resize((C,C),Image.Resampling.LANCZOS)
def beret(sp):
 x,y,w,h,ang=sp['hat'];im=surface();d=ImageDraw.Draw(im); a=math.radians(ang)
 def P(u,v):return (x+u*math.cos(a)-v*math.sin(a),y+u*math.sin(a)+v*math.cos(a))
 def Q(L):return [P(*p) for p in L]
 # tailored cranberry beret, soft lobed crown and thick band.
 smooth_shape(d,[Q([(-w*.47,5),(-w*.57,-h*.2),(-w*.43,-h*.7),(-w*.16,-h*.8)]),Q([(-w*.16,-h*.8),(w*.06,-h*.95),(w*.42,-h*.85),(w*.47,-h*.35)]),Q([(w*.47,-h*.35),(w*.56,1),(w*.37,8),(w*.21,11)]),Q([(w*.21,11),(-w*.02,14),(-w*.35,14),(-w*.47,5)])],'#A94C55','#301D26',1.5)
 smooth_shape(d,[Q([(-w*.39,5),(-w*.15,9),(w*.18,8),(w*.38,3)]),Q([(w*.38,3),(w*.36,10),(w*.21,13),(0,13)]),Q([(0,13),(-w*.22,14),(-w*.39,12),(-w*.39,5)])],'#713842','#301D26',1.2)
 line(d,Q([(-w*.27,-h*.49),(-w*.16,-h*.58),(w*.0,-h*.65),(w*.13,-h*.59)]),'#D17A7B',2.2)
 line(d,Q([(-w*.025,-h*.76),(w*.0,-h*.93),(w*.06,-h*.99)]),'#582F39',3.5)
 # tiny warm pin, oriented on visible band
 px,py=P(w*.25,6);ellipse(d,(px-3,py-3,px+3,py+3),'#F5CE8B','#583B30',.7)
 return finish(im)
def collar(sp,style):
 x,y,w,h,ori=sp['neck'];im=surface();d=ImageDraw.Draw(im);left=x-w/2;right=x+w/2
 fill='#B8515D' if style=='a' else '#5188A2';deep='#743943' if style=='a' else '#345C77';light='#D98483' if style=='a' else '#8DC0CF'
 # flexible narrow wrapping fabric; upper edge follows the approved neck curve.
 smooth_shape(d,[[(left,y-6),(left+w*.24,y+2),(right-w*.24,y+2),(right,y-7)],[(right,y-7),(right+2,y),(right+2,y+7),(right-2,y+9)],[(right-2,y+9),(right-w*.28,y+15),(left+w*.24,y+15),(left+1,y+8)],[(left+1,y+8),(left-3,y+3),(left-1,y-4),(left,y-6)]],fill,'#2D2029',1.5)
 line(d,[(left+7,y-1),(x,y+6),(right-7,y-1)],light,1.5)
 # knot/streamers depending on camera view. Back shows band, not front bow unrealistically.
 if style=='a':
  if ori=='back':
   ellipse(d,(x-6,y+6,x+6,y+17),deep,'#2D2029',1.2)
  elif ori=='back-left':
   knot=x-22;shape(d,[(knot-6,y+11),(knot-20,y+7),(knot-19,y+22),(knot-5,y+17)],fill,'#38252B',1.5);ellipse(d,(knot-6,y+8,knot+6,y+19),deep,'#38252B',1.1)
  else:
   knot=x-4 if ori=='front' else x-18
   shape(d,[(knot-5,y+12),(knot-23,y+3),(knot-22,y+27),(knot-5,y+20)],fill,'#36232B',1.5)
   shape(d,[(knot+5,y+12),(knot+23,y+4),(knot+22,y+26),(knot+5,y+20)],fill,'#36232B',1.5)
   ellipse(d,(knot-7,y+10,knot+7,y+22),deep,'#36232B',1.3)
 elif ori in ('front','left','side'):
  knot=x-8 if ori=='front' else x-17
  smooth_shape(d,[[(knot-7,y+8),(knot-9,y+24),(knot-9,y+36),(knot-17,y+44)],[(knot-17,y+44),(knot-9,y+48),(knot+2,y+48),(knot+7,y+42)],[(knot+7,y+42),(knot+10,y+30),(knot+6,y+19),(knot+4,y+9)],[(knot+4,y+9),(knot+2,y+8),(knot-4,y+7),(knot-7,y+8)]],fill,'#253744',1.5)
  line(d,[(knot-12,y+39),(knot+5,y+40)],light,2)
  line(d,[(knot-10,y+44),(knot-11,y+49)],deep,1.7);line(d,[(knot-5,y+45),(knot-6,y+50)],deep,1.7);line(d,[(knot,y+45),(knot,y+49)],deep,1.7)
 else:
  knot=x+18;shape(d,[(knot-5,y+8),(knot+9,y+7),(knot+18,y+24),(knot+11,y+36),(knot+1,y+31)],fill,'#253744',1.5)
  line(d,[(knot+3,y+28),(knot+13,y+30)],light,2)
 return finish(im)
def glasses(sp):
 im=surface();d=ImageDraw.Draw(im);eyes=sp['glasses'];ori=sp['neck'][-1]
 # Thin honey-brown wire frames: no opaque lenses or oversized novelty eyewear.
 for x,y,rx,ry in eyes:
  ellipse(d,(x-rx,y-ry,x+rx,y+ry),None,'#292326',3.1)
  ellipse(d,(x-rx,y-ry,x+rx,y+ry),None,'#D2A36D',1.7)
  line(d,[(x-rx*.65,y-ry*.74),(x-rx*.37,y-ry*.93)],'#F0CB95',1)
 if len(eyes)==2:
  x,y,rx,ry=eyes[0];x2,y2,rx2,ry2=eyes[1];ln=B((x+rx,y),(x+rx+9,y-6),(x2-rx2-9,y2-6),(x2-rx2,y2));line(d,ln,'#D2A36D',2.3)
  line(d,[(x-rx,y-2),(x-rx-7,y-5)],'#D2A36D',2.0);line(d,[(x2+rx2,y2-2),(x2+rx2+9,y2-6)],'#D2A36D',2.0)
 elif len(eyes)==1:
  x,y,rx,ry=eyes[0];line(d,[(x+rx,y-3),(x+rx+18,y-8),(x+rx+32,y-6),(x+rx+33,y)],'#D2A36D',2.7)
 elif ori=='back-left':
  # side temple only, front rims are genuinely hidden behind the head.
  x=sp['head'][2][0];line(d,[(x+39,159),(x+48,150),(x+56,151),(x+58,156)],'#D2A36D',2.7)
 else:
  x=sp['head'][2][0];line(d,[(x-71,149),(x-73,158),(x-70,162)],'#D2A36D',2.6);line(d,[(x+71,149),(x+73,158),(x+70,162)],'#D2A36D',2.6)
 return finish(im)
def compose(layers,show_lid=False,style=None):
 im=Image.new('RGBA',(C,C))
 for l in sorted(layers,key=lambda x:x['drawOrder']):
  if not l.get('defaultVisible',True) and not show_lid:continue
  im.alpha_composite(Image.open(D/l['path']).convert('RGBA'),(l['x'],l['y']))
 return im
def sticker(im):
 alpha=im.getchannel('A');out=Image.new('RGBA',(C,C),'#DDD6CA')
 edge=Image.new('RGBA',(C,C),'#473B3C');edge.putalpha(alpha.filter(ImageFilter.MaxFilter(11)))
 ivory=Image.new('RGBA',(C,C),'#FFF6DF');ivory.putalpha(alpha.filter(ImageFilter.MaxFilter(9)))
 out.alpha_composite(edge);out.alpha_composite(ivory);out.alpha_composite(im);return out.convert('RGB')
def build_view(view,spec):
 original=Image.open(D/'sources'/f'{view}.png').convert('RGBA')
 base,facel,eyelid=face_and_lid(view,original,spec)
 a=np.asarray(base).copy();orig=np.asarray(original);alpha=a[:,:,3];inside=alpha>0
 parts=sorted([(n,*spec[n]) for n in body_names if n in spec],key=lambda x:x[1]);order={n:o for n,o,p,pv in parts}
 owner=np.full((C,C),-1,np.int16); # nearest labeled anatomical part for unassigned edge pixels
 torso_index=[i for i,p in enumerate(parts) if p[0]=='torso'][0]
 # Ownership cut geometry has deliberate z order. Torso fallback consumes all unassigned pixels.
 for i,(n,o,p,pv) in enumerate(parts):
  if p is not None:owner[polygon(p)&inside]=i
 unassigned=inside&(owner<0)
 if unassigned.any():
  _,nearest=ndimage.distance_transform_edt(owner<0,return_indices=True);owner[unassigned]=owner[nearest[0][unassigned],nearest[1][unassigned]]
 # Remove every disconnected shard from ownership and attach it to nearest OTHER
 # anatomical part; never allow a moving leg to carry a stray island from another paw.
 for _ in range(2):
  for i,(n,__,___,____) in enumerate(parts):
   mask=(owner==i)&inside;lab,nc=ndimage.label(mask);sz=np.bincount(lab.ravel());sz[0]=0
   if nc>1 and sz.max()>0:
    stray=mask&(lab!=sz.argmax())
    other=inside&(owner>=0)&(owner!=i)
    _,near=ndimage.distance_transform_edt(~other,return_indices=True);owner[stray]=owner[near[0][stray],near[1][stray]]
 layers=[];rgb=a[:,:,:3];solid=alpha>243
 for i,(n,o,p,pv) in enumerate(parts):
  owned=(owner==i)&inside
  if not owned.any():continue
  # extend under all higher-z pieces where unpainted skin is actually hidden at rest.
  overlap={'torso':26,'head':8,'tail':20,'fore-far':24,'hind-far':24,'fore-near':12,'hind-near':12}.get(n,12)
  extension=(ndimage.distance_transform_edt(~owned)<=overlap)&solid&(owner>i)
  # Limit underpainting to actual proximal pivot. A torso extension along an
  # entire head silhouette would leave a ghost ear when head turns.
  yy,xx=np.indices((C,C))
  if n=='torso':
   allowed=np.zeros((C,C),bool)
   for j,(other,oo,pp,op) in enumerate(parts):
    if j>i:
     r=33 if other=='head' else 52
     allowed|=(owner==j)&(((xx-op[0])**2+(yy-op[1])**2)<r*r) if other in ('head','tail') else (owner==j)
   extension&=allowed
  elif n in ('fore-near','fore-far','hind-near','hind-far','tail'):
   extension&=(((xx-pv[0])**2+(yy-pv[1])**2)<35**2)

  # Foreground head/tail contours remain drawn exactly from source. Hidden patch samples
  # original ink from the owner's dark interior, avoiding stray face/line copies.
  valid=owned&(rgb.max(2)<35)&solid
  if view=='back' and n in ('head','torso'):
   yy=np.arange(C)[:,None];tail_idx=next(j for j,q in enumerate(parts) if q[0]=='tail');behind=(owner==tail_idx)&solid
   extension|=(behind&(yy<218)) if n=='head' else (behind&(yy>=195))
  if view=='sleep-left' and n=='torso':
   tail_idx=next(j for j,q in enumerate(parts) if q[0]=='tail');extension|=(owner==tail_idx)&solid
  hidden_rgb=near_fill(rgb,extension,valid)
  mask=owned|extension
  # Remove disconnected hidden underpaint (it otherwise becomes a floating chip).
  labels,count=ndimage.label(mask);validlab=np.unique(labels[owned]);validlab=validlab[validlab>0];mask=np.isin(labels,validlab)
  lay=mask_rgba(hidden_rgb,alpha,mask)
  l=save_layer(lay,Path('views')/view/(n+'.png'),n,n,pv,o,{'overlapPixels':overlap})
  if l:layers.append(l)
 if facel:
  l=save_layer(facel,Path('views')/view/'face.png','face','head',spec['head'][2],66);layers.append(l)
 if eyelid and eyelid.getbbox():
  l=save_layer(eyelid,Path('views')/view/'eyelid.png','eyelid','head',spec['head'][2],67,{'defaultVisible':False,'state':'closed'});layers.append(l)
 outfits={}
 for style in ('a','b'):
  oo=[]
  for name,anchor,category,img,draw in [('beret' if style=='a' else 'glasses','head','headwear',beret(spec) if style=='a' else glasses(spec),82),('bowtie' if style=='a' else 'scarf','torso','neckwear',collar(spec,style),57)]:
   if name=='glasses' and view in ('back-left','back'):continue
   layer=save_layer(img,Path('views')/view/'outfits'/style/(name+'.png'),name,anchor, spec[anchor][2],draw,{'category':category,'style':style})
   if layer:oo.append(layer)
  outfits[style]={'name':'Cranberry beret & ribbon' if style=='a' else 'Sky scarf & wire glasses','layers':oo, 'occludedCategories':['headwear'] if style=='b' and view in ('back-left','back') else []}
 recon=compose(layers);recon.save(D/'views'/view/'reconstructed.png')
 # Compare clean-art RGBA silhouette and original. No hidden region extension changes outward mask.
 src=np.asarray(original).astype('int32');dst=np.asarray(recon).astype('int32')
 opaque=src[:,:,3]>245;diff=np.abs(src-dst)
 metrics={'alphaMAE':float(diff[:,:,3].mean()),'opaqueRGBMAE':float(diff[:,:,:3][opaque].mean()),'alphaSilhouetteIoU':float(((src[:,:,3]>127)&(dst[:,:,3]>127)).sum()/max(1,((src[:,:,3]>127)|(dst[:,:,3]>127)).sum()))}
 for n,ol in [('base',[]),('a',outfits['a']['layers']),('b',outfits['b']['layers'])]:
  sticker(compose(layers+ol)).save(D/'views'/view/f'preview-{n}.png')
 return {'canvasWidth':C,'canvasHeight':C,'source':f'sources/{view}.png','sourceDirection':view,'pose':spec.get('pose','standing'),'layers':sorted(layers,key=lambda x:x['drawOrder']),'outfits':outfits,'occluded':spec['occluded'],'quality':metrics}
def main():
 chosen=sys.argv[1:] or list(specs)
 pack={'schemaVersion':1,'name':'Mochi black cat layered standing art','canvasWidth':C,'canvasHeight':C,'coordinateSpace':'absolute source pixels, top-left origin','outline':{'style':'global silhouette after composition','ivory':'#FFF6DF','widthPixels':4,'outerInk':'#473B3C','outerWidthPixels':1},'mirror':{'front-right':'front-left','right':'left','back-right':'back-left'},'views':{}}
 for view in chosen:pack['views'][view]=build_view(view,specs[view])
 (D/'art_pack.json').write_text(json.dumps(pack,indent=2,ensure_ascii=False))
 print([(k,len(v['layers']),v['quality']) for k,v in pack['views'].items()])
if __name__=='__main__':main()
