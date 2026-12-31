"""アザラシのキャラクターの案を描く。docs/images/seal/ と docs/characters.html を作り直す"""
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
if __name__=='__main__':
    os.makedirs('docs/images/seal',exist_ok=True)
    for f in os.listdir('docs/images/seal'): os.remove('docs/images/seal/'+f)
    h='';k=0
    for t,d,L in S:
        h+=f'<h2>{t}</h2>\n<p>{d}</p>\n<div class="chara">\n'
        for n,bg,s in L:
            k+=1; assert '@' not in s,n
            open(f'docs/images/seal/{k:02}.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="20 20 370 310"><rect x="20" y="20" width="370" height="310" fill="{bg}"/><ellipse cx="200" cy="309" rx="112" ry="9" fill="{D}" opacity=".10"/>{s}</svg>\n')
            h+=f'<figure><img src="images/seal/{k:02}.svg" alt=""><figcaption>{k} {n}</figcaption></figure>\n'
        h+='</div>\n\n'
    p_='docs/characters.html'; m='<!-- ここから先は tools/draw_seals.py が作る -->\n'; e='<!-- ここまで -->'
    x=open(p_).read(); a=x.index(m)+len(m); open(p_,'w').write(x[:a]+h+x[x.index(e):]); print(k)
