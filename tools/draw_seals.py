"""アザラシのキャラクターの案を描く。docs/marketing/images/seal/ と docs/marketing/characters.html を作り直す"""
import os
D='#1d2f3a'
def rc(x,y,r=0,s=1):
    return f'<g transform="translate({x},{y}) rotate({r}) scale({s})"><path d="M-24-38H24V34l-8-6-8 6-8-6-8 6-8-6-8 6z" fill="#fff" stroke="{D}" stroke-width="4" stroke-linejoin="round"/><path d="M-13-25H13M-14-11H2M9-11h5M-14 1H2M9 1h5M-14 14H14" stroke="#8fa5b0" stroke-width="3.5" stroke-linecap="round"/></g>'
def ball(x,y,s=1):
    return f'<g transform="translate({x},{y}) scale({s})"><path d="M-6-32L16-30L32-12L30 12L14 30L-12 31L-31 14L-30-12Z" fill="#fff" stroke="{D}" stroke-width="4" stroke-linejoin="round"/><path d="M-6-32L-2-10L-30-12M-2-10L16-30M-2-10L8 6L32-12M8 6L14 30M8 6L-14 10L-31 14M-14 10L-12 31" fill="none" stroke="#b4c4cc" stroke-width="3"/></g>'
def face(cx,cy,s=1,mood='open',muz='#fff',nose=D):
    e={'open':f'<ellipse cx="-44" cy="-4" rx="13" ry="15" fill="{D}"/><ellipse cx="44" cy="-4" rx="13" ry="15" fill="{D}"/><circle cx="-40" cy="-10" r="5" fill="#fff"/><circle cx="48" cy="-10" r="5" fill="#fff"/><circle cx="-48" cy="3" r="2.5" fill="#fff"/><circle cx="40" cy="3" r="2.5" fill="#fff"/>',
       'happy':f'<path d="M-58 2q14-20 28 0M30 2q14-20 28 0" fill="none" stroke="{D}" stroke-width="7" stroke-linecap="round"/>',
       'sleep':f'<path d="M-58-4q14 14 28 0M30-4q14 14 28 0" fill="none" stroke="{D}" stroke-width="6" stroke-linecap="round"/>'}[mood]
    return f'''<g transform="translate({cx},{cy}) scale({s})">{e}<circle cx="-34" cy="-32" r="4" fill="{D}" opacity=".55"/><circle cx="34" cy="-32" r="4" fill="{D}" opacity=".55"/>
<ellipse cx="-64" cy="20" rx="13" ry="8" fill="#ff9d94" opacity=".7"/><ellipse cx="64" cy="20" rx="13" ry="8" fill="#ff9d94" opacity=".7"/>
<ellipse cx="-15" cy="21" rx="19" ry="15" fill="{muz}"/><ellipse cx="15" cy="21" rx="19" ry="15" fill="{muz}"/>
<path d="M-11 4Q0-3 11 4Q9 15 0 16Q-9 15-11 4Z" fill="{nose}"/><path d="M0 16V22M-15 24Q-7 32 0 23Q7 32 15 24" fill="none" stroke="{D}" stroke-width="4" stroke-linecap="round"/>
<path d="M-28 20L-52 15M-28 27L-51 31M28 20L52 15M28 27L51 31" stroke="{D}" stroke-width="2.5" stroke-linecap="round" opacity=".6"/></g>'''
def front(fill,extra='',mood='open',muz='#fff',arms=True,belly=None):
    s=f'<path d="M160 292Q140 316 116 306Q124 286 150 278M240 292Q260 316 284 306Q276 286 250 278" fill="{fill}" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'
    s+=f'<path d="M200 96C268 96 314 146 316 208C318 270 276 300 200 300S82 270 84 208C86 146 132 96 200 96Z" fill="{fill}" stroke="{D}" stroke-width="5"/>'
    if belly: s+=f'<ellipse cx="200" cy="262" rx="70" ry="33" fill="{belly}"/>'
    s+=extra+face(200,186,1,mood,muz)
    if arms: s+=f'<path d="M96 232Q66 246 62 274Q90 282 116 260M304 232Q334 246 338 274Q310 282 284 260" fill="{fill}" stroke="{D}" stroke-width="5" stroke-linejoin="round" stroke-linecap="round"/>'
    return s
spots=lambda c:''.join(f'<ellipse cx="{x}" cy="{y}" rx="{a}" ry="{b}" fill="{c}"/>' for x,y,a,b in[(150,118,11,8),(178,108,7,5),(246,116,12,8),(276,142,8,6),(120,146,7,6),(106,214,8,10),(294,212,8,10),(128,262,12,8),(160,280,8,5),(270,266,12,8),(238,282,8,5)])
def side(fill,mood='sleep',muz='#fff'):
    return f'''<path d="M308 254Q346 246 362 214Q374 236 358 254Q380 262 372 286Q344 286 316 276Z" fill="{fill}" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>
<path d="M136 128C196 126 236 158 268 200C292 232 322 246 330 262C334 290 280 300 200 300C96 300 42 286 42 216C42 162 82 128 136 128Z" fill="{fill}" stroke="{D}" stroke-width="5"/>{face(132,214,.95,mood,muz)}
<path d="M206 262Q200 298 238 306Q256 288 244 260" fill="{fill}" stroke="{D}" stroke-width="5" stroke-linejoin="round" stroke-linecap="round"/>'''
W='#fdfefe';G='#c3d0d8';B='#9cc6e8'
def st(w=5,c=D,f='none'): return f'fill="{f}" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"'
def p(d,f='none',w=5,c=D): return f'<path d="{d}" {st(w,c,f)}/>'
def o(x,y,a,b=None,f='none',w=5,c=D): return f'<ellipse cx="{x}" cy="{y}" rx="{a}" ry="{b or a}" {st(w,c,f)}/>'
def r(x,y,w,h,f,rx=4,sw=5): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" {st(sw,D,f)}/>'
def g(s,t): return f'<g transform="{t}">{s}</g>'
_face=face
def face(cx,cy,s=1,mood='open',muz='#eef4f7',nose=D):
    """目を差し替えられる顔"""
    if mood in('open','happy','sleep'): return _face(cx,cy,s,mood,muz,nose)
    base=_face(cx,cy,s,'sleep',muz,nose).replace(f'<path d="M-58-4q14 14 28 0M30-4q14 14 28 0" fill="none" stroke="{D}" stroke-width="6" stroke-linecap="round"/>','@')
    big=f'<ellipse cx="-44" cy="-4" rx="13" ry="15" fill="{D}"/><ellipse cx="44" cy="-4" rx="13" ry="15" fill="{D}"/>'
    hi='<circle cx="-40" cy="-10" r="5" fill="#fff"/><circle cx="48" cy="-10" r="5" fill="#fff"/>'
    star=lambda x:f'<path d="M{x}-20L{x+5}-9L{x+17}-7L{x+8} 1L{x+10} 13L{x} 7L{x-10} 13L{x-8} 1L{x-17}-7L{x-5}-9Z" fill="#f4b92e" stroke="{D}" stroke-width="3" stroke-linejoin="round"/>'
    e={'wink':f'<ellipse cx="-44" cy="-4" rx="13" ry="15" fill="{D}"/><circle cx="-40" cy="-10" r="5" fill="#fff"/>'+p('M30 0q14-14 28 0',w=6),
     'wow':o(-44,-4,17,19,'#fff',4)+o(44,-4,17,19,'#fff',4)+f'<circle cx="-44" cy="-4" r="7" fill="{D}"/><circle cx="44" cy="-4" r="7" fill="{D}"/>',
     'worry':big+hi+p('M-62-24L-36-34M62-24L36-34',w=5)+'<path d="M80-40q10 15 0 20q-10-5 0-20Z" fill="#6bb7ea"/>',
     'cry':p('M-58-6q14 14 28 0M30-6q14 14 28 0',w=6)+'<path d="M-50 8q-6 26 2 44h10q4-22-2-44ZM50 8q6 26-2 44h-10q-4-22 2-44Z" fill="#6bb7ea" opacity=".85"/>',
     'angry':big+hi+p('M-62-30L-32-18M62-30L32-18',w=6),
     'star':star(-44)+star(44),
     'half':big+hi+f'<path d="M-60-22H-28V-5H-60ZM28-22H60V-5H28Z" fill="@@"/>'+p('M-59-5H-29M29-5H59',w=5)}[mood]
    return base.replace('@',e,1)
W='#fdfefe';G='#c3d0d8';B='#9cc6e8';GR='#1b9a80';Y='#f4c95a';R='#e0483c';BR='#a9743a'
SP=spots('#8fa3af')
def F(over='',mood='open',fill=W,mark='',muz=None,under='',belly=''):
    muz=muz or('#eef4f7' if fill==W else '#fff')
    s=front(fill,mark+belly,'open',muz).replace(_face(200,186,1,'open',muz),face(200,186,1,mood,muz)).replace('@@',fill)
    return under+s+over
laptop=r(140,236,120,66,'#dfe7eb',7)+o(200,268,9,f='#fff',w=3)+p('M124 304H276',w=9)
def stamp(x,y,k=0,s=1): return g(r(-13,-34,26,38,R,8)+r(-22,2,44,16,'#c23a30',4),f'translate({x},{y}) rotate({k}) scale({s})')
def pencil(x,y,k,s=1): return g(r(-7,-46,14,66,Y,2,4)+f'<path d="M-7 20L0 38L7 20Z" fill="{D}"/>'+r(-7,-54,14,10,'#ff9d94',2,4),f'translate({x},{y}) rotate({k}) scale({s})')
coin=lambda x,y,q=15:o(x,y,q,f=Y,w=4)+p(f'M{x} {y-q*.45}V{y+q*.45}',w=3)
book=f'<g transform="translate(200,268)"><rect x="-62" y="-30" width="124" height="60" rx="5" fill="#fff" stroke="{D}" stroke-width="5"/><path d="M0-28V28" stroke="{D}" stroke-width="3"/><path d="M-50-14h36M-50 0h36M-50 14h22M14-14h20" stroke="#8fa5b0" stroke-width="4" stroke-linecap="round"/><circle cx="38" cy="8" r="14" fill="none" stroke="{R}" stroke-width="4"/>'+p('M31 8l5 6 9-11',w=4,c=R)+'</g>'
purse=f'<path d="M126 238Q200 262 274 238Q278 292 200 292T126 238Z" fill="#0b3b31"/>'+rc(200,262,-6,.72)+f'<path d="M128 262Q200 282 272 262Q268 298 200 298T128 262Z" fill="#157a66"/>'+p('M126 262Q200 284 274 262',w=9,c='#e8b33c')+o(192,279,8,f=Y,w=2.5,c='#b98717')+o(209,279,8,f=Y,w=2.5,c='#b98717')
glasses=f'<circle cx="156" cy="182" r="29" fill="#fff" fill-opacity=".25" stroke="#c0392b" stroke-width="6"/><circle cx="244" cy="182" r="29" fill="#fff" fill-opacity=".25" stroke="#c0392b" stroke-width="6"/>'+p('M185 180Q200 172 215 180',w=6,c='#c0392b')
cap=f'<path d="M200 74L262 94L200 114L138 94Z" fill="{D}"/><path d="M166 102V120Q200 134 234 120V102L200 114Z" fill="{D}"/>'+p('M256 95V122',c=Y)+o(256,126,6,f=Y,w=1,c=Y)
phones=p('M96 176Q104 84 200 84T304 176',w=11,c='#51606b')+r(80,160,26,50,R,11)+r(294,160,26,50,R,11)
hachi=f'<path d="M108 148Q200 112 292 148L298 166Q200 130 102 166Z" fill="#fff" stroke="{D}" stroke-width="4" stroke-linejoin="round"/>'+o(200,139,10,f=R,w=0)+p('M298 158L332 142M298 160L330 170',w=6,c=D)
pile=''.join(rc(x,y,k,.8) for x,y,k in[(92,262,-30),(136,276,12),(312,264,26),(262,280,-14),(180,284,40),(226,272,-50),(338,290,70),(66,292,80)])
magn=p('M300 252L322 282',w=12,c=BR)+o(278,222,33,f='#dff1fb',w=8)+p('M260 212q8-12 20-12',w=5,c='#fff')
face_scale=lambda s,cx,cy:g(s,f'translate({cx},{cy})')
def mini(x,y,s,fill=W,mood='open',mark=''): return g(F('',mood,fill,mark),f'translate({x-200*s},{y-306*s}) scale({s})')
tail=lambda f:p('M308 254Q346 246 362 214Q374 236 358 254Q380 262 372 286Q344 286 316 276Z',f)
S=[
('表情','LINEのスタンプのように、記事や漫画で使い回す',[
 ('ふつう','#d8edfa',F()),('にっこり','#e6f5c8',F(mood='happy')),('ウインク','#ffe3e0',F(mood='wink')),('びっくり','#fff0c9',F(p('M200 62V36M150 72L136 50M250 72L264 50',w=7,c='#e39a2d'),'wow')),
 ('こまった','#e9e3f7',F(mood='worry')),('なみだ','#d8edfa',F(mood='cry')),('おこ','#ffe3e0',F(p('M288 88q12 10 4 26M314 100q-14 2-22 14M286 116q14-4 26 8',w=5,c=R),'angry')),('きらきら','#fff0c9',F(mood='star')),
 ('ねむい','#e9e3f7',F(mood='half')),('すやすや','#d8edfa',F(o(232,222,20,f='#cfeafa',w=3),'sleep'))]),
('毛の色','同じ形のまま、色だけ変える',[
 ('ごまふ','#e6f5c8',F(fill=G,mark=SP)),('よる','#fff0c9',F(fill='#5d7180',muz='#dfe7eb')),('まるなげ緑','#e6f5c8',F(fill=GR,muz='#e6f5c8')),
 ('そら','#d8edfa',F(fill=B)),('さくら','#ffe3e0',F(fill='#f9bfc9')),('きん','#fff0c9',F(fill=Y,muz='#fff6da')),('みけ','#ffe9d6',F(mark='<path d="M116 146Q142 106 184 98Q180 140 134 158Z" fill="#d98c4a"/><path d="M230 100Q290 116 304 160Q262 156 240 130Z" fill="#51606b"/><ellipse cx="146" cy="274" rx="30" ry="14" fill="#d98c4a"/>'))]),
('ソフトの場面','まるなげ会計の動きを、1匹で説明する',[
 ('まるなげ','#e6f5c8','<g transform="translate(0,14)">'+F(mood='happy')+'</g>'+ball(200,72,.95)+p('M154 58q-10 14-4 30M246 58q10 14 4 30',w=4)),
 ('ぱくっ','#ffe9d6',F(f'<path d="M162 206H238Q240 262 200 262T162 206Z" fill="#7c2d2d" stroke="{D}" stroke-width="4"/><path d="M178 250Q200 236 222 250Q214 260 200 260T178 250Z" fill="#ff8f7d"/>'+rc(222,216,22,.72),'happy')),
 ('領収書の山','#fff0c9',F(pile,'wow')),
 ('これ、なに？','#e9e3f7',F(rc(200,266,0,.7)+p('M310 92q2-24 24-24t22 22q0 14-22 22v12',w=9,c='#7d6fae')+o(334,142,5,f='#7d6fae',w=1,c='#7d6fae'),'worry')),
 ('できたよ','#d8edfa',F(book+p('M112 262q16-12 32 0M288 262q-16-12-32 0',W),'happy')),
 ('承認','#ffe3e0',F(stamp(322,238,16,1.1)+o(98,92,34,w=7,c=R)+p('M82 92l12 14 22-26',w=8,c=R),'happy')),
 ('ミスチェック','#d8edfa',F(magn)),
 ('がま口','#ffe9d6',F(purse,'open',GR,muz='#e6f5c8')),
 ('AIとチャット','#e6f5c8',F(p('M250 34H350Q364 34 364 48V84Q364 98 350 98H296L276 116V98H250Q236 98 236 84V48Q236 34 250 34Z','#fff')+''.join(o(x,66,6,f=GR,w=0) for x in(276,300,324))+laptop,'happy')),
 ('バックアップ','#eceef0',F(r(132,240,136,62,'#8fa5b0',8)+o(200,271,20,f='#dfe7eb',w=5)+p('M200 271V258M200 271L210 276',w=4)+o(248,271,4,f=D),'half')),
 ('年を締める','#fff0c9',F(r(128,232,144,68,'#fff',5)+f'<path d="M128 232H272V250H128Z" fill="{R}" stroke="{D}" stroke-width="5"/>'+p('M178 274l16 16 32-30',w=9,c=GR),'happy')),
 ('ごろね','#e9e3f7',side(W,'sleep','#eef4f7')+rc(300,196,18,.62)+rc(252,146,-14,.55)+p('M184 92h22l-22 22h22M222 62h16l-16 16h16',w=5,c='#7d6fae'))]),
('フリーランスの仕事','記事の「読む人」に合わせて着替える',[
 ('せんせい','#fff0c9',F(glasses+cap+p('M330 262L352 176',w=7,c=BR))),
 ('エンジニア','#d8edfa',F(phones+laptop)),
 ('デザイナー','#ffe3e0',F(f'<path d="M124 126Q116 82 194 76T290 104Q292 124 262 122Q190 116 124 126Z" fill="#8e44ad" stroke="{D}" stroke-width="5"/>'+p('M206 76l6-14',w=7)+p('M330 262L348 196',w=8,c=BR)+f'<path d="M342 198Q340 176 356 164Q362 184 354 202Z" fill="{R}" stroke="{D}" stroke-width="4"/>','wink')),
 ('カメラマン','#eceef0',F(r(140,240,120,62,'#3c4a54',9)+r(176,228,46,16,'#3c4a54',4)+o(200,271,23,f='#dfe7eb')+o(200,271,12,f='#6bb7ea',w=4)+o(244,254,4,f=R,w=1))),
 ('ライター','#fff0c9',F(pencil(330,214,16)+g(r(-46,-26,92,54,'#fff',3)+p('M-32-10H30M-32 4H20M-32 18H26',w=4,c='#8fa5b0'),'translate(196,270)'))),
 ('配信者','#e9e3f7',F(phones+p('M300 208Q290 250 232 238',w=5,c='#51606b')+o(226,236,11,8,'#51606b',3)+r(316,40,54,26,R,6,3)+p('M330 48v10M342 48v10M354 48v10',w=4,c='#fff'),'star')),
 ('料理人','#ffe9d6',F(f'<path d="M150 116V84Q122 76 134 54T176 44Q200 24 224 44T266 54Q278 76 250 84V116Q200 104 150 116Z" fill="#fff" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+p('M336 256V196',w=9,c=BR)+o(336,184,14,20,'#dfe7eb'),'happy')),
 ('大工','#fff0c9',F(f'<path d="M112 134Q116 66 200 66T288 134Z" fill="{Y}" stroke="{D}" stroke-width="5"/>'+p('M98 136Q200 116 302 136',w=11)+p('M200 68V108',w=9,c='#e39a2d')+p('M334 262L342 190',w=9,c=BR)+r(316,172,54,22,'#8fa5b0',4))),
 ('配達','#e6f5c8',F(f'<path d="M116 134Q118 78 200 78T284 134Z" fill="{GR}" stroke="{D}" stroke-width="5"/><path d="M180 134Q250 118 322 142Q316 152 284 150Q230 138 180 134Z" fill="#00614f" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+r(148,240,104,62,'#d9a86c')+p('M200 240V302',w=10,c='#f3dcb8'),'happy')),
 ('農家','#e6f5c8',F(f'<ellipse cx="200" cy="124" rx="132" ry="22" fill="#e9c879" stroke="{D}" stroke-width="5"/><path d="M134 122Q136 66 200 66T266 122Q200 138 134 122Z" fill="#f0d592" stroke="{D}" stroke-width="5"/>'+p('M136 110Q200 126 264 110',w=9,c=R)+g(f'<path d="M-14-20Q0-34 14-20Q10 26 0 40Q-10 26-14-20Z" fill="#ee8434" stroke="{D}" stroke-width="4"/>'+p('M0-28V-48M-4-28L-16-44M4-28L16-44',w=5,c='#3f9b45'),'translate(334,228) rotate(16)'),'happy')),
 ('美容師','#ffe3e0',F(g(o(-12,24,11,w=6)+o(12,24,11,w=6)+p('M-7 14L14-36M7 14L-14-36',w=7,c='#8fa5b0'),'translate(334,220) rotate(14)')+g(r(-30,-8,60,12,'#7d6fae',3,4)+p('M-22 6v12M-12 6v12M-2 6v12M8 6v12M18 6v12',w=4),'translate(78,226) rotate(-20)'),'wink')),
 ('音楽','#d8edfa',F(g(o(0,24,34,28,'#c77a3b')+r(-7,-78,14,78,'#7a4a24',3,4)+o(0,20,10,f=D)+p('M-3-70V38M3-70V38',w=1.5,c='#fff'),'translate(214,262) rotate(52) scale(.95)')+p('M322 118V74L352 66V108',w=5)+o(314,120,9,7,D)+o(344,110,9,7,D),'happy'))]),
('季節','1年の流れで、絵を変える',[
 ('お正月','#ffe3e0',F(o(200,92,34,20,'#fff')+o(200,64,16,14,'#f08a2c')+p('M200 50q8-10 18-8',w=5,c='#3f9b45')+r(150,236,100,54,R,4)+p('M200 236V290',w=8,c=Y),'happy')),
 ('申告がんばる','#fff0c9',F(hachi+pencil(332,214,14),'angry')),
 ('さくら','#ffe3e0',F(''.join(g(''.join(g(o(0,-10,7,10,'#f7a8b8',2.5),f'rotate({a})') for a in range(0,360,72))+o(0,0,4,f=Y,w=1),f'translate({x},{y}) scale({q})') for x,y,q in[(250,106,1.3),(66,90,.9),(338,116,.8),(108,54,.7),(320,50,1)]),'happy')),
 ('なつやすみ','#d8edfa',F(p('M92 238Q200 290 308 238Q322 276 296 290Q200 326 104 290Q78 276 92 238Z',R)+f'<path d="M132 254L124 300L158 307L164 264ZM236 264L242 307L276 300L268 254Z" fill="#fff"/>'+f'<path d="M124 162H190V186Q188 204 158 204T124 186ZM210 162H276V186Q276 204 244 204T210 186Z" fill="{D}"/>'+p('M190 168H210',w=6)+p('M136 172l12 14M222 172l12 14',w=4,c='#fff'))),
 ('おつきみ','#fff0c9','<circle cx="312" cy="82" r="44" fill="#f7d36b"/>'+F(''.join(o(x,y,13,f='#fff',w=4) for x,y in[(176,282),(200,282),(224,282),(188,262),(212,262),(200,243)])+r(150,294,100,14,BR,3),'star')),
 ('ハロウィン','#e9e3f7',F(f'<path d="M154 112L212 26L250 112Q200 126 154 112Z" fill="#5b3f8c" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+o(202,114,86,14,'#5b3f8c')+o(326,262,32,26,'#ee8434')+p('M314 256l6-8 6 8zM330 256l6-8 6 8zM312 268q14 14 28 0',D,3)+p('M326 236v-10',w=6,c='#3f9b45'),'wink')),
 ('サンタ','#ffe3e0',F(f'<path d="M124 124Q140 52 210 50Q268 52 304 96Q262 84 268 124Z" fill="{R}" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+r(110,112,176,24,'#fff',12)+o(306,102,14,f='#fff'),'happy')),
 ('年末の駆け込み','#eceef0',F(hachi+rc(76,72,-24,.7)+rc(330,70,24,.7)+rc(362,140,50,.6)+rc(48,140,-50,.6)+laptop,'cry'))]),
('変わり種','ほとんど悪ふざけ',[
 ('もちアザラシ','#e6f5c8',o(200,268,122,42,'#fff')+g(F(mood='sleep'),'translate(40,-6) scale(.8)')+o(200,66,17,14,'#f08a2c')+p('M200 52q8-9 16-7',w=5,c='#3f9b45')),
 ('だるまアザラシ','#fff0c9',f'<path d="M200 86C284 86 318 150 316 212C312 274 270 304 200 304S88 274 84 212C82 150 116 86 200 86Z" fill="{R}" stroke="{D}" stroke-width="5"/>'+o(200,190,94,60,'#fff6ea',0)+face(200,186,.95,'open')+f'<circle cx="242" cy="182" r="15" fill="#fff" stroke="{D}" stroke-width="4"/>'+p('M136 268Q200 292 264 268M152 286Q200 302 248 286',w=6,c=Y)),
 ('おにぎりアザラシ','#d8edfa',f'<path d="M200 74Q222 74 240 104L312 244Q330 298 278 302H122Q70 298 88 244L160 104Q178 74 200 74Z" fill="{W}" stroke="{D}" stroke-width="5"/>'+face(200,196,.92,'happy')+f'<path d="M152 246H248V302H152Z" fill="#2c4a3e" stroke="{D}" stroke-width="5"/>'),
 ('ロボアザラシ','#e6f5c8',p('M200 98V66',w=6)+o(200,58,11,f='#a7dc3c',w=4)+F(f'<rect x="122" y="146" width="156" height="92" rx="42" fill="#12302a"/>'+p('M142 186q14-20 28 0M230 186q14-20 28 0',w=8,c='#c3f25c')+f'<path d="M189 196Q200 189 211 196Q209 207 200 208T189 196Z" fill="#c3f25c"/>'+p('M185 216Q193 224 200 215Q207 224 215 216',w=4,c='#c3f25c'))),
 ('電卓アザラシ','#eceef0',r(104,74,192,230,W,34)+r(126,92,148,38,'#cfe3b8',6,4)+p('M238 102v18M252 102v18',w=4)+face(200,184,.92,'half').replace('@@',W)+''.join(r(x,y,34,22,c,6,3.5) for y,cs in((236,('#dfe7eb','#dfe7eb','#ffcf9e')),(266,('#dfe7eb','#dfe7eb',R))) for x,c in zip((134,183,232),cs))),
 ('ハンコアザラシ','#ffe3e0',r(118,60,164,176,W,76)+face(200,154,.86,'happy')+r(98,232,204,34,'#c77a3b',8)+r(112,266,176,26,R,5)),
 ('ゆきだるま','#d8edfa',o(200,246,98,60,'#fff')+g(F(mood='happy'),'translate(62,14) scale(.69)')+f'<path d="M162 80L167 38H233L238 80Z" fill="#3c4a54" stroke="{D}" stroke-width="5"/>'+p('M148 81H252',w=8)+o(200,246,5,f=D)+o(200,272,5,f=D)),
 ('三段がさね','#fff0c9',mini(200,306,.5,G,'worry',SP)+mini(200,222,.42,B,'open')+mini(200,150,.36,W,'happy')),
 ('おやこ','#ffe9d6',g(F(fill=G,mark=SP,mood='happy'),'translate(-16,28) scale(.9)')+mini(318,308,.42)),
 ('かくれんぼ','#d8edfa',F(mood='wow')+f'<path d="M20 236L70 214L130 232L190 206L262 230L320 208L390 232V330H20Z" fill="#fff" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'),
 ('スーパー','#ffe3e0',p('M120 230Q66 268 52 312Q200 330 348 312Q334 268 280 230Z',R)+F(f'<path d="M106 158Q200 130 294 158Q300 206 256 210Q222 212 200 194Q178 212 144 210Q100 206 106 158Z" fill="{GR}" stroke="{D}" stroke-width="4"/>'+face(200,186,1,'open'))),
 ('王さま','#e9e3f7',F(f'<path d="M144 112L134 48L172 78L200 36L228 78L266 48L256 112Q200 98 144 112Z" fill="{Y}" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+o(200,88,8,f=R,w=3)+coin(92,296)+coin(66,288)+coin(320,296)+coin(346,286),'half'))]),
]

def dot(x,y,q=6,c=D): return f'<circle cx="{x}" cy="{y}" r="{q}" fill="{c}"/>'
def nl(d,c,extra=''): return f'<path d="{d}" fill="{c}" {extra}/>'
def cheeks(x,y,d,a=12,b=8,c='#ff9d94'): return ''.join(f'<ellipse cx="{x+k*d}" cy="{y}" rx="{a}" ry="{b}" fill="{c}" opacity=".75"/>' for k in(-1,1))
def fluffy():
    import math
    n=26; P=[(200+114*math.cos(2*math.pi*i/n),200+100*math.sin(2*math.pi*i/n)) for i in range(n)]
    d=f'M{P[0][0]:.0f} {P[0][1]:.0f}'
    for i in range(1,n+1):
        a=2*math.pi*(i-.5)/n; x,y=P[i%n]; d+=f'Q{200+140*math.cos(a):.0f} {200+124*math.sin(a):.0f} {x:.0f} {y:.0f}'
    return d+'Z'
def pixels():
    A=['.....######.....','...##wwwwww##...','..#wwwwwwwwww#..','.#wwwwwwwwwwww#.','.#wwwwwwwwwwww#.','#wwwkwwwwwwkwww#','#wwwkwwkkwwkwww#','#wppwwwkkwwwppw#','#wwwwwkwwkwwwww#','##wwwwwwwwwwww##','#g#wwwwwwwwww#g#','#gg#wwwwwwww#gg#','.##.########.##.']
    c={'#':D,'w':W,'k':D,'p':'#ff9d94','g':'#dce6eb'}
    return '<g shape-rendering="crispEdges">'+''.join(f'<rect x="{80+x*15}" y="{108+y*15}" width="15.3" height="15.3" fill="{c[v]}"/>' for y,l in enumerate(A) for x,v in enumerate(l) if v!='.')+'</g>'
DESIGN=[
 ('ころん','いまのアザラシ。丸くて、だれにでも好かれる','#d8edfa',F()),
 ('ぺたんこ','線がなく、形だけ。アプリのアイコンに一番向く','#00614f',
  nl('M70 250Q40 254 34 288Q74 296 106 270ZM330 250Q360 254 366 288Q326 296 294 270Z','#c9dfe8')+nl('M200 84C284 84 330 150 330 220C330 286 284 306 200 306S70 286 70 220C70 150 116 84 200 84Z','#fff')+dot(140,196,13)+dot(260,196,13)+nl('M180 208Q200 198 220 208Q216 228 200 230Q184 228 180 208Z',D)+cheeks(200,226,92,17,11)),
 ('のっぽ','まっすぐ立つ。何を考えているか分からない','#fff0c9',
  p('M156 292Q132 296 122 310H278Q268 296 244 292',G)+f'<path d="M200 40C246 40 258 74 258 116V280Q258 306 200 306T142 280V116C142 74 154 40 200 40Z" fill="{G}" stroke="{D}" stroke-width="5"/><path d="M200 156Q236 160 236 230T200 296T164 230T200 156Z" fill="#eef3f6"/>'+p('M144 170Q118 190 122 226Q142 222 152 200M256 170Q282 190 278 226Q258 222 248 200',G)+dot(174,96,6)+dot(226,96,6)+o(200,108,9,6,D,1)+p('M190 124H210',w=4)+p('M176 112L150 106M176 118L150 122M224 112L250 106M224 118L250 122',w=2.5)),
 ('にとうしん','頭が大きく、二本足で立つ。漫画で動かしやすい','#ffe3e0',
  p('M158 288Q140 312 172 308H190V284M242 288Q260 312 228 308H210V284',W)+f'<path d="M152 214Q140 296 200 298T248 214Z" fill="{W}" stroke="{D}" stroke-width="5"/>'+p('M154 232Q116 226 104 200Q132 192 160 214M246 232Q284 238 300 262Q270 274 240 250',W)+f'<path d="M200 44C274 44 304 88 304 138C304 194 262 218 200 218S96 194 96 138C96 88 126 44 200 44Z" fill="{W}" stroke="{D}" stroke-width="5"/>'+face(200,138,1.05,'open')),
 ('とろけ','床でとけている。やる気はゼロ','#e9e3f7',
  f'<path d="M36 296Q24 262 76 252Q110 246 122 222Q144 184 200 184T278 222Q290 246 324 252Q376 262 364 296Q360 308 330 306H70Q40 308 36 296Z" fill="{W}" stroke="{D}" stroke-width="5"/>'+p('M158 238h26M216 238h26',w=6)+o(200,250,11,7,D,1)+p('M186 264q7 7 14 0q7 7 14 0',w=4)+cheeks(200,258,62,15,8)+p('M66 280q18-8 30 4M334 280q-18-8-30 4',w=4)),
 ('らくがき','一筆で描いたようなゆるさ。だれでも描ける','#fff',
  p('M92 282C70 210 116 120 196 112C286 104 330 190 314 280C300 312 268 292 262 284C232 306 168 308 142 284C130 300 104 306 92 282',w=6)+dot(166,186,6)+dot(232,182,6)+p('M192 200q8-5 15 0q-3 9-8 9t-7-9M199 210q-2 12-14 9M199 210q4 12 15 6',w=5)+p('M150 206l-26-6M150 214l-24 8M250 202l26-8M250 211l26 5',w=4)+p('M300 268q22-4 40-24q14 22-6 34q22 4 18 24q-28 2-42-14',w=6)),
 ('ばなな','本物のアザラシがよくやる、反り返りのポーズ','#d8edfa',
  p('M318 176Q318 132 346 106Q350 132 344 146Q364 138 380 148Q366 180 336 196Z',G)+f'<path d="M66 136C62 92 108 70 144 90C172 106 170 150 196 190C224 226 282 212 316 168Q336 172 342 192C322 262 260 306 184 306C104 306 74 246 78 194Q66 170 66 136Z" fill="{G}" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+''.join(o(x,y,a,b,'#8fa3af',0,'none') for x,y,a,b in[(150,206,10,7),(180,236,12,8),(222,246,10,7),(262,234,9,6),(136,240,8,6),(196,274,11,7),(150,112,7,5),(246,270,8,5),(298,206,7,5)])+dot(108,126,8)+dot(111,123,2.5,'#fff')+o(66,140,9,7,D,1)+p('M70 152Q84 164 100 156',w=4)+p('M88 146L118 150M88 152L114 164',w=2.5)+f'<ellipse cx="122" cy="150" rx="11" ry="7" fill="#ff9d94" opacity=".7"/>'+p('M124 236Q98 262 106 290Q138 284 152 254',G)),
 ('ぬいぐるみ','ボタンの目と縫い目。グッズにしたくなる','#ffe9d6',
  g(front('#f3e3cc','','open','#fff8ec').replace(_face(200,186,1,'open','#fff8ec'),''),'translate(0,0)')+f'<path d="M200 100V150M200 236V294" stroke="#b98a5a" stroke-width="4" stroke-dasharray="9 8" stroke-linecap="round"/>'+''.join(o(x,184,17,f='#5b4636',w=4)+dot(x-5,180,2.8,'#f3e3cc')+dot(x+5,180,2.8,'#f3e3cc')+dot(x-5,189,2.8,'#f3e3cc')+dot(x+5,189,2.8,'#f3e3cc') for x in(152,248))+o(200,204,31,21,'#fff8ec',3)+o(200,196,11,8,'#8a4b3a',3)+p('M200 204V214M190 216q10 7 20 0',w=4)+f'<rect x="252" y="236" width="38" height="34" rx="4" fill="#9cc6e8" stroke="{D}" stroke-width="3" stroke-dasharray="6 5" transform="rotate(-12 271 253)"/>'),
 ('もふもふ','赤ちゃんの毛がふわふわ。さわりたくなる','#cfe6f5',
  o(150,298,26,12,W)+o(250,298,26,12,W)+f'<path d="{fluffy()}" fill="{W}" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'+dot(162,200,17)+dot(238,200,17)+dot(168,193,6.5,'#fff')+dot(244,193,6.5,'#fff')+dot(157,208,3,'#fff')+dot(233,208,3,'#fff')+o(200,218,9,6,D,1)+p('M190 230q5 6 10 0q5 6 10 0',w=4)+cheeks(200,226,68,15,9)),
 ('ぶさかわ','目が離れて、口がでかい。一度見たら忘れない','#e6f5c8',
  p('M92 262Q58 272 50 302Q92 312 122 286M308 262Q342 272 350 302Q308 312 278 286','#b7a78f')+f'<path d="M200 112C292 112 330 170 330 226C330 286 280 306 200 306S70 286 70 226C70 170 108 112 200 112Z" fill="#b7a78f" stroke="{D}" stroke-width="5"/>'+dot(108,186,8)+dot(292,186,8)+p('M92 172L122 168M308 172L278 168',w=6)+o(166,228,46,33,'#e4d9c6')+o(234,228,46,33,'#e4d9c6')+o(200,200,24,15,D,1)+f'<ellipse cx="193" cy="195" rx="7" ry="3.5" fill="#fff" opacity=".6"/>'+p('M170 268Q200 256 230 268',w=6)+''.join(dot(x,y,3) for x,y in[(140,222),(152,236),(138,240),(260,222),(248,236),(262,240)])),
 ('しごとにん','ネクタイをしめた、できるアザラシ。信用できそう','#eceef0',
  p('M130 236Q86 248 82 290Q120 288 146 262M270 236Q314 248 318 290Q280 288 254 262','#4d6472')+f'<path d="M200 60C262 60 290 104 290 160C290 226 300 306 200 306S110 226 110 160C110 104 138 60 200 60Z" fill="#4d6472" stroke="{D}" stroke-width="5"/><path d="M146 226L200 246L254 226Q266 300 200 303Q134 300 146 226Z" fill="#fff" stroke="{D}" stroke-width="4" stroke-linejoin="round"/>'+f'<path d="M190 240H210L206 256L216 288L200 300L184 288L194 256Z" fill="{GR}" stroke="{D}" stroke-width="4" stroke-linejoin="round"/>'+o(162,150,20,13,'#fff',4)+o(238,150,20,13,'#fff',4)+dot(166,152,7)+dot(234,152,7)+p('M136 126L184 140M264 126L216 140',w=8)+o(184,186,22,15,'#dfe7eb',0,'none')+o(216,186,22,15,'#dfe7eb',0,'none')+o(200,174,12,8,D,1)+p('M184 194Q202 204 222 190',w=5)+p('M168 184L140 178M168 191L140 194M232 184L260 178M232 191L260 194',w=2.5)),
 ('ドット','昔のゲーム風。画面のすみで動かすとかわいい','#d9d2f3',pixels()),
]

BODY='M200 96C268 96 314 146 316 208C318 270 276 300 200 300S82 270 84 208C86 146 132 96 200 96Z'
FOOT='M160 292Q140 316 116 306Q124 286 150 278M240 292Q260 316 284 306Q276 286 250 278'
HAND='M96 232Q66 246 62 274Q90 282 116 260M304 232Q334 246 338 274Q310 282 284 260'
def nose(x=200,y=196,k=1,c=D): return f'<path d="M{x-11*k} {y-6*k}Q{x} {y-13*k} {x+11*k} {y-6*k}Q{x+9*k} {y+5*k} {x} {y+6*k}Q{x-9*k} {y+5*k} {x-11*k} {y-6*k}Z" fill="{c}"/>'
def mouth(x=200,y=208,k=1,w=4,c=D): return p(f'M{x} {y-6*k}V{y}M{x-15*k} {y+2*k}Q{x-7*k} {y+10*k} {x} {y+1*k}Q{x+7*k} {y+10*k} {x+15*k} {y+2*k}',w=w,c=c)
def whisk(x=200,y=208,d=28,l=24,w=2.5,c=D): return p(''.join(f'M{x+k*d} {y-2}L{x+k*(d+l)} {y-7}M{x+k*d} {y+5}L{x+k*(d+l)} {y+9}' for k in(-1,1)),w=w,c=c)
def shine(x,y,a,b=None):
    b=b or a; return f'<ellipse cx="{x}" cy="{y}" rx="{a}" ry="{b}" fill="{D}"/>'+dot(x+a*.3,y-b*.4,a*.4,'#fff')+dot(x-a*.35,y+b*.45,a*.2,'#fff')
def bod(f=W,w=5,c=D,b=BODY): return p(FOOT,f,w,c)+p(b,f,w,c)
def hand(f=W,w=5,c=D): return p(HAND,f,w,c)
COUSIN=[
 ('てんめ','目を点にした。ゆるくて、描くのも楽','#d8edfa',bod()+dot(150,190,6.5)+dot(250,190,6.5)+nose(200,200)+mouth(200,212)+whisk(200,210)+cheeks(200,212,72)+hand()),
 ('うるうる','目を大きくした。お願いされたら断れない','#ffe3e0',bod()+shine(152,186,22,25)+shine(248,186,22,25)+nose(200,208,.75)+mouth(200,217,.75,3.5)+cheeks(200,222,74,15,9)+hand()),
 ('よりめ','目と鼻をまん中に集めた。ちょっとおとぼけ','#fff0c9',bod()+shine(172,180,11,13)+shine(228,180,11,13)+o(200,206,30,18,'#eef4f7',0,'none')+nose(200,196,1.1)+mouth(200,209)+whisk(200,207,34,22)+cheeks(200,210,60)+hand()),
 ('したあご','目と鼻を下に寄せた。おでこが広くて赤ちゃんらしい','#e9e3f7',bod()+shine(152,224,13,15)+shine(248,224,13,15)+nose(200,232,.9)+mouth(200,243,.9)+whisk(200,241)+cheeks(200,246,68)+hand()),
 ('よこなが','もっと低くて横に長い。どっしり','#e6f5c8',p('M138 294Q112 316 88 306Q96 288 126 280M262 294Q288 316 312 306Q304 288 274 280',W)+p('M200 146C300 146 346 184 346 228C346 280 296 302 200 302S54 280 54 228C54 184 100 146 200 146Z',W)+shine(140,212,13,15)+shine(260,212,13,15)+o(200,234,34,16,'#eef4f7',0,'none')+nose(200,224,1.1)+mouth(200,237)+whisk(200,235,38,26)+cheeks(200,238,86,15,9)+p('M66 254Q40 262 34 288Q60 296 88 276M334 254Q360 262 366 288Q340 296 312 276',W)),
 ('ちびて','まんまるで、手がちょこん。ボールみたい','#d8edfa',o(172,302,20,9,W)+o(228,302,20,9,W)+o(200,198,106,104,W)+shine(154,186,13,15)+shine(246,186,13,15)+nose(200,198)+mouth(200,210)+whisk(200,208)+cheeks(200,214,72)+p('M150 246Q136 268 154 272Q168 268 168 250M250 246Q264 268 246 272Q232 268 232 250',W)),
 ('ふとせん','線を太くした。小さく出しても見える','#ffe9d6',bod(w=12)+dot(152,188,14)+dot(248,188,14)+nose(200,204,1.5)+mouth(200,222,1.3,8)+cheeks(200,220,78,16,11)+hand(w=12)),
 ('わらいぐち','口を開けて笑う。いちばん元気','#fff0c9',bod()+shine(152,178,13,15)+shine(248,178,13,15)+nose(200,190)+f'<path d="M168 206Q200 216 232 206Q232 250 200 250T168 206Z" fill="#8c3535" stroke="{D}" stroke-width="4" stroke-linejoin="round"/><path d="M180 240Q200 226 220 240Q212 249 200 249T180 240Z" fill="#ff8f7d"/>'+cheeks(200,206,74)+hand()),
]
def fil(i,b): return f'<filter id="{i}" x="-20%" y="-20%" width="140%" height="140%">{b}</filter>'
def simple(c=D,w=4): return dot(156,186,9,c)+dot(244,186,9,c)+nose(200,200,1,c)+mouth(200,212,1,w,c)+whisk(200,210,28,24,w*.7,c)
FLAVOR=[
 ('すいさい','にじんだ絵の具。やさしい記事に合う','#fdfaf3',fil('a','<feTurbulence baseFrequency=".035" numOctaves="3" seed="4"/><feDisplacementMap in="SourceGraphic" scale="14"/><feGaussianBlur stdDeviation="1.6"/>')+f'<g filter="url(#a)"><path d="{FOOT}" fill="#8fb9d6" opacity=".7"/><path d="{BODY}" fill="#a9cbe2" opacity=".75"/><path d="{HAND}" fill="#8fb9d6" opacity=".7"/><ellipse cx="248" cy="240" rx="56" ry="44" fill="#6f9fc2" opacity=".4"/><ellipse cx="150" cy="140" rx="40" ry="24" fill="#fff" opacity=".5"/><ellipse cx="132" cy="216" rx="20" ry="13" fill="#f29a94" opacity=".7"/><ellipse cx="268" cy="216" rx="20" ry="13" fill="#f29a94" opacity=".7"/></g>'+simple('#3d566b',3.5)),
 ('クレヨン','こどもが描いたようなざらざら','#fffdf5',fil('a','<feTurbulence baseFrequency=".09" numOctaves="3" seed="7"/><feDisplacementMap in="SourceGraphic" scale="11"/>')+f'<g filter="url(#a)">'+p('M96 210L150 130M100 250L200 110M122 272L246 118M152 286L284 134M190 292L304 160M232 292L312 200M270 280L312 236',w=11,c='#bcd9ee')+p(BODY,w=9,c='#3b6ea5')+p(FOOT,w=9,c='#3b6ea5')+p(HAND,w=9,c='#3b6ea5')+cheeks(200,216,72,17,11,'#ff7f73')+dot(156,186,10,'#33383d')+dot(244,186,10,'#33383d')+nose(200,200,1.2,'#33383d')+mouth(200,214,1.2,6,'#33383d')+'</g>'),
 ('すみえ','筆で描いた和風。かけ軸にしたい','#f3ecdc',fil('a','<feTurbulence baseFrequency=".02 .05" numOctaves="4" seed="9"/><feDisplacementMap in="SourceGraphic" scale="12"/>')+'<g filter="url(#a)"><ellipse cx="236" cy="230" rx="66" ry="54" fill="#222" opacity=".13"/><path d="M98 262C62 170 132 92 204 94C290 98 338 188 304 262C292 288 252 300 200 300C196 294 250 286 284 258C318 190 270 116 204 112C142 110 92 176 110 256Z" fill="#222"/><path d="M96 238Q64 252 58 280Q92 284 118 262Q90 268 78 270Q86 254 100 246ZM304 238Q336 252 342 280Q308 284 282 262Q310 268 322 270Q314 254 300 246Z" fill="#222"/></g>'+dot(158,188,8,'#222')+dot(242,188,8,'#222')+nose(200,202,1,'#222')+mouth(200,214,1,4,'#222')+whisk(200,212,30,28,2,'#222')+f'<rect x="334" y="54" width="34" height="34" rx="4" fill="#c8372d"/>'+o(351,71,9,f='none',w=3.5,c='#f3ecdc')),
 ('おりがみ','紙を折った形。きっちりして賢そう','#ffe3e0','<path d="M62 282L104 226L130 282Z" fill="#b9d3e4"/><path d="M338 282L296 226L270 282Z" fill="#9fbfd5"/><path d="M200 92L112 150L84 236L130 300H200Z" fill="#fff"/><path d="M200 92L288 150L316 236L270 300H200Z" fill="#e3edf4"/><path d="M200 92L112 150L200 176Z" fill="#eef5f9"/><path d="M200 92L288 150L200 176Z" fill="#d2e1eb"/><path d="M84 236L130 300L160 250Z" fill="#dce8f0"/><path d="M316 236L270 300L240 250Z" fill="#c6d8e4"/><path d="M200 196L164 214L200 246L236 214Z" fill="#f7fafc"/><path d="M200 196L236 214L200 246Z" fill="#dfe9f0"/><path d="M186 200H214L200 216Z" fill="#1d2f3a"/><path d="M144 186L160 178L172 192L156 200ZM256 186L240 178L228 192L244 200Z" fill="#1d2f3a"/>'),
 ('ねんど','立体でつやつや。動画にすると映える','#cfe6f5','<defs><radialGradient id="a" cx=".36" cy=".25" r=".85"><stop offset="0" stop-color="#fff"/><stop offset=".55" stop-color="#e6eef4"/><stop offset="1" stop-color="#9db4c6"/></radialGradient><radialGradient id="b" cx=".35" cy=".3" r=".8"><stop offset="0" stop-color="#5b6d79"/><stop offset="1" stop-color="#0f1a21"/></radialGradient></defs>'+f'<path d="{FOOT}" fill="url(#a)"/><path d="{BODY}" fill="url(#a)"/><ellipse cx="72" cy="262" rx="34" ry="19" transform="rotate(-38 72 262)" fill="url(#a)"/><ellipse cx="328" cy="262" rx="34" ry="19" transform="rotate(38 328 262)" fill="url(#a)"/><ellipse cx="184" cy="214" rx="23" ry="18" fill="url(#a)"/><ellipse cx="216" cy="214" rx="23" ry="18" fill="url(#a)"/><circle cx="152" cy="186" r="16" fill="url(#b)"/><circle cx="248" cy="186" r="16" fill="url(#b)"/><ellipse cx="200" cy="200" rx="14" ry="10" fill="url(#b)"/>'+dot(147,180,4.5,'#fff')+dot(243,180,4.5,'#fff')+cheeks(200,216,72,17,11,'#ff9d94')),
 ('ネオン','夜の看板。深夜の駆け込み申告に','#14132b',fil('a','<feGaussianBlur stdDeviation="7"/>')+f'<g filter="url(#a)" opacity=".9">'+p(BODY,w=11,c='#22d3ee')+p(HAND,w=11,c='#22d3ee')+p(FOOT,w=11,c='#22d3ee')+'</g>'+p(BODY,w=4,c='#d5faff')+p(HAND,w=4,c='#d5faff')+p(FOOT,w=4,c='#d5faff')+f'<g filter="url(#a)">'+cheeks(200,216,72,16,9,'#ff4fa3')+'</g>'+p('M142 192q14-20 28 0M230 192q14-20 28 0',w=5,c='#ffe45c')+nose(200,204,1,'#ff7cc0')+mouth(200,216,1,4,'#ff7cc0')),
 ('ほくおく','北欧の布のような模様入り。おしゃれ','#f2ead8',nl(FOOT,'#24495e')+nl(HAND,'#24495e')+nl(BODY,'#2f6079')+''.join(nl(f'M{x} {y}q-9-14 0-26q9 12 0 26M{x} {y}q-16-4-20-17q16 1 20 17M{x} {y}q16-4 20-17q-16 1-20 17','#f2ead8') for x,y in[(200,140),(150,276),(200,286),(250,276),(118,238),(282,238)])+dot(156,186,13,'#f2ead8')+dot(244,186,13,'#f2ead8')+dot(156,186,6,'#1d2f3a')+dot(244,186,6,'#1d2f3a')+nl('M182 200Q200 188 218 200Q214 222 200 224Q186 222 182 200Z','#e07a4f')+cheeks(200,214,70,12,8,'#e07a4f')),
 ('アメコミ','太い影と点々。ヒーローもの','#ffd84d','<defs><pattern id="a" width="13" height="13" patternUnits="userSpaceOnUse" patternTransform="rotate(30)"><circle cx="6" cy="6" r="4" fill="#5aa9e6"/></pattern></defs>'+''.join(f'<path d="M200 200L{x} {y}L{u} {v}Z" fill="#ffb52e"/>' for x,y,u,v in[(20,20,90,20),(170,20,250,20),(330,20,390,40),(390,120,390,190),(20,110,20,180)])+bod(w=9)+f'<path d="M290 140Q330 210 280 276Q240 302 180 299Q250 272 270 220Q280 180 262 118Z" fill="url(#a)"/>'+p(BODY,w=9)+shine(152,186,17,20)+shine(248,186,17,20)+p('M126 158L170 166M274 158L230 166',w=9)+nose(200,206,1.2)+p('M172 224Q200 244 232 218',w=6)+hand(w=9)),
 ('ししゅう','糸で縫ったワッペン。グッズ向き','#3f6f63',f'<path d="{BODY}" fill="#f7f1e3" stroke="#d9a441" stroke-width="13" stroke-linejoin="round"/>'+''.join(f'<path d="{d}" fill="{f}" stroke="{c}" stroke-width="5" stroke-dasharray="3 5"/>' for d,f,c in[(BODY,'none','#8a5a1c'),(HAND,'#f7f1e3','#b98a5a'),(FOOT,'#f7f1e3','#b98a5a')])+''.join(p(f'M{x-11} {y}H{x+11}',w=3,c='#e58a7c') for x in(130,270) for y in(208,214,220))+''.join(p(f'M{x-9} {y}H{x+9}',w=3.6,c='#3a2e28') for x in(156,244) for y in(178,183,188,193))+''.join(p(f'M{200-q} {y}H{200+q}',w=3.6,c='#3a2e28') for q,y in((12,198),(9,203),(4,208)))+mouth(200,218,1,4,'#3a2e28')),
 ('こくばん','チョークの線だけ。先生役の記事に','#2f5546',fil('a','<feTurbulence baseFrequency=".6" numOctaves="2" seed="3" result="n"/><feDisplacementMap in="SourceGraphic" in2="n" scale="5"/>')+'<g filter="url(#a)">'+p(BODY,w=6,c='#f4f4ec')+p(HAND,'#2f5546',6,'#f4f4ec')+p(FOOT,w=6,c='#f4f4ec')+simple('#f4f4ec',5)+cheeks(200,214,72,15,8,'#ff9fb0')+p('M52 60H122M87 60V104M296 62h50M296 80h34',w=4,c='#ffe27a')+'</g>'),
 ('ゼリー','ぷるぷるで透けている。涼しげ','#fff6da','<defs><linearGradient id="a" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9be7e0" stop-opacity=".75"/><stop offset="1" stop-color="#2fa9b5" stop-opacity=".9"/></linearGradient></defs>'+rc(252,264,24,.6)+f'<path d="{FOOT}" fill="url(#a)"/><path d="{BODY}" fill="url(#a)"/><path d="{HAND}" fill="url(#a)"/>'+p('M112 190Q118 134 168 116',w=11,c='#fff')+dot(186,110,5.5,'#fff')+''.join(o(x,y,q,f='none',w=2.5,c='#e8fffc') for x,y,q in[(280,170,8),(296,196,5),(124,262,7),(150,278,4)])+simple('#125a66',4)+cheeks(200,214,72,13,8,'#ff9d94')),
 ('ミニマル','半円と点だけ。ロゴにそのまま使える','#fff',nl('M70 290A130 130 0 0 1 330 290Z',GR)+dot(158,232,9,'#fff')+dot(242,232,9,'#fff')+nl('M184 248H216L200 266Z','#fff')),
]
if __name__=='__main__':
    os.makedirs('docs/marketing/images/seal',exist_ok=True)
    for f in os.listdir('docs/marketing/images/seal'): os.remove('docs/marketing/images/seal/'+f)
    h='<h2>デザインの案</h2>\n<p>ここから1匹を選ぶ。いまのところ、Aが一番。</p>\n';k=0
    svg=lambda f,bg,s:open(f'docs/marketing/images/seal/{f}.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="20 20 370 310"><rect x="20" y="20" width="370" height="310" fill="{bg}"/><ellipse cx="200" cy="309" rx="112" ry="9" fill="{D}" opacity=".10"/>{s}</svg>\n')
    for t,d,L,names in[('体つきと顔が違うもの','',DESIGN,'ABCDEFGHIJKL'),('Aの兄弟','Aの目や体つきを、少しずつ変えたもの',COUSIN,[f'A{i}' for i in range(1,30)]),('絵のタッチが違うもの','形はAのまま、画材や描き方を変えたもの',FLAVOR,'MNOPQRSTUVWXYZ')]:
        h+=f'<h3>{t}</h3>\n'+(f'<p>{d}</p>\n' if d else '')+'<div class="chara">\n'
        for c,(n,d,bg,s) in zip(names,L):
            assert '@' not in s,n
            svg(c,bg,s); h+=f'<figure><img src="images/seal/{c}.svg" alt=""><figcaption>{c} {n}<small>{d}</small></figcaption></figure>\n'
        h+='</div>\n\n'
    h+='<h2>Aの着せ替え</h2>\n<p>選んだ1匹を、こんなふうに使い回す。</p>\n\n'
    for t,d,L in S:
        h+=f'<h3>{t}</h3>\n<p>{d}</p>\n<div class="chara">\n'
        for n,bg,s in L:
            k+=1; assert '@' not in s,n
            svg(f'{k:02}',bg,s)
            h+=f'<figure><img src="images/seal/{k:02}.svg" alt=""><figcaption>{k} {n}</figcaption></figure>\n'
        h+='</div>\n\n'
    p_='docs/marketing/characters.html'; m='<!-- ここから先は tools/draw_seals.py が作る -->\n'; e='<!-- ここまで -->'
    x=open(p_).read(); a=x.index(m)+len(m); open(p_,'w').write(x[:a]+h+x[x.index(e):]); print(k)
