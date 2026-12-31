"""漫画を描く。縦読みの漫画と、4コマ。描き方は docs/marketing/comic.html。 実行: python3 tools/draw_comic.py"""
import base64,os
from draw_seals import *
FONT='font-family="Yu Gothic UI,Hiragino Sans,Noto Sans CJK JP,Noto Sans JP,sans-serif" font-weight="700"'
CW,CH=620,470

def text(x,y,s,z=25,c=D): return f'<text x="{x}" y="{y}" font-size="{z}" text-anchor="middle" {FONT} fill="{c}">{s}</text>'
def bubble(right,top,lines,tail,z=25):
    """縦書きの吹き出し。right は右の端。lines は右の行から。tail は話す人の口の近く"""
    w=len(lines)*z*1.42+30; h=max(map(len,lines))*z+42; x=right-w; tx,ty=tail; b=top+h-4; m=min(max(tx,x+42),right-42)
    s=f'<path d="M{m-13} {b}L{tx} {ty}L{m+13} {b}Z" fill="#fff" stroke="{D}" stroke-width="4" stroke-linejoin="round"/><rect x="{x}" y="{top}" width="{w}" height="{h}" rx="30" fill="#fff" stroke="{D}" stroke-width="4"/><path d="M{m-11} {b-2}L{tx} {ty-6}L{m+11} {b-2}Z" fill="#fff"/>'
    return s+''.join(f'<text x="{right-15-z*1.42*(i+.5):.0f}" y="{top+21}" font-size="{z}" {FONT} fill="{D}" style="writing-mode:vertical-rl">{l}</text>' for i,l in enumerate(lines))
def seal(x,y,s,over='',mood='open',**k): return f'<ellipse cx="{x}" cy="{y}" rx="{112*s}" ry="{9*s}" fill="{D}" opacity=".12"/>'+g(F(over,mood,**k),f'translate({x-200*s},{y-309*s}) scale({s})')
def teacher(x,y,s,mood='open'): return seal(x,y,s,glasses+cap+p('M330 262L352 176',w=7,c=BR),mood,fill=G,mark=SP)
def ledger(x,y,w,h,left,right,z=22):
    m=x+w/2
    s=f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="#fff" stroke="{D}" stroke-width="4"/><path d="M{m} {y}V{y+h}M{x} {y+42}H{x+w}" stroke="{D}" stroke-width="3"/>'+text(x+w/4,y+30,'借方',23,'#1f6fb2')+text(x+w*3/4,y+30,'貸方',23,'#c23a30')
    return s+''.join(text(a,y+46+z*1.02+i*z*1.45,l,z) for a,L in((x+w/4,left),(x+w*3/4,right)) for i,l in enumerate(L))
def save(name,title,panels):
    """コマは右上、左上、右下、左下の順に並べる"""
    s=''
    for i,(bg,body) in enumerate(panels):
        x=20+(1-i%2)*(CW+20); y=96+(i//2)*(CH+20)
        s+=f'<svg x="{x}" y="{y}" width="{CW}" height="{CH}" viewBox="0 0 {CW} {CH}"><rect width="{CW}" height="{CH}" fill="{bg}"/>{body}</svg><rect x="{x}" y="{y}" width="{CW}" height="{CH}" rx="4" fill="none" stroke="{D}" stroke-width="5"/>'
    os.makedirs('docs/marketing/images/comic',exist_ok=True)
    open(f'docs/marketing/images/comic/{name}.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1300 1076"><rect width="1300" height="1076" fill="#fff"/>{text(650,64,title,40)}{s}</svg>\n')

def say(x,y,lines,tail=None,z=36,fill='#fff'):
    """横書きの吹き出し。(x,y) は左上。tail は話す人の口の近く"""
    w=max(sum(.55 if ord(c)<256 else 1 for c in l) for l in lines)*z+56; h=len(lines)*z*1.5+36; s=''
    if tail:
        tx,ty=tail; m=min(max(tx,x+60),x+w-60); b=y+h-4 if ty>y else y+4; k=-7 if ty>y else 7
        s=f'<path d="M{m-17} {b}L{tx} {ty}L{m+17} {b}Z" fill="#fff" stroke="{D}" stroke-width="5" stroke-linejoin="round"/>'; e=f'<path d="M{m-14} {b-k*.4}L{tx} {ty+k}L{m+14} {b-k*.4}Z" fill="#fff"/>'
    s+=f'<rect x="{x}" y="{y}" width="{w:.0f}" height="{h:.0f}" rx="34" fill="{fill}" stroke="{D}" stroke-width="5"/>'+(e if tail else '')
    return s+''.join(text(x+w/2,y+18+z*(1.08+1.5*i),l,z) for i,l in enumerate(lines))
def note(y,lines,z=34,c=D): return ''.join(text(400,y+i*z*1.6,l,z,c) for i,l in enumerate(lines))
def scroll(name,panels):
    """縦読みの漫画。panels は上から (高さ, 枠を付けるか, 絵)。幅は800、背景は白"""
    y=0; s=''
    for h,frame,body in panels:
        s+=f'<svg y="{y}" width="800" height="{h}" viewBox="0 0 800 {h}">'+(f'<rect x="24" y="4" width="752" height="{h-8}" rx="8" fill="#fff" stroke="{D}" stroke-width="6"/>' if frame else '')+body+'</svg>'; y+=h+44
    y-=44
    open(f'docs/marketing/images/comic/{name}.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 {y}"><rect width="800" height="{y}" fill="#fff"/>{s}</svg>\n')
def picture(file,x,y,w,h):
    b=base64.b64encode(open('docs/marketing/images/comic/'+file,'rb').read()).decode()
    return f'<image x="{x}" y="{y}" width="{w}" height="{h}" href="data:image/png;base64,{b}"/><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="none" stroke="{D}" stroke-width="5"/>'
def kana(x,c,color,d): return f'<text x="{x}" y="330" font-size="220" text-anchor="middle" {FONT} fill="{color}">{c}</text>'+d

if __name__=='__main__':
    BL,RD='#1f6fb2','#c23a30'
    melt=lambda x,y,s:g(DESIGN[4][3],f'translate({x-200*s},{y-309*s}) scale({s})')
    desk=lambda s:s+'<rect y="560" width="800" height="60" fill="#c99a63"/>'+p('M0 560H800',w=6)
    pair='<rect x="90" y="250" width="300" height="190" rx="20" fill="#e3f0fa"/><rect x="410" y="250" width="300" height="190" rx="20" fill="#fbe6e3"/>'+text(240,335,'左',80,BL)+text(560,335,'右',80,RD)+text(240,410,'借方',46)+text(560,410,'貸方',46)
    scroll('debit-credit-scroll',[
     (618,False,text(400,92,'借方・貸方って何？',56)+say(440,140,['かり…かた？'],(480,268))+desk(seal(400,570,1.25,laptop))),
     (640,True,say(60,40,['借りる？ 貸す？'],None)+say(390,140,['どういうこと…？'],(470,262))+seal(400,690,1.9,mood='wow')),
     (680,True,say(60,40,['あの、ぼく','何か借りてます？'],(210,340))+say(330,206,['借りるとか貸すとかは、','いったん忘れて。'],(590,380),32)+seal(200,650,1.15,mood='worry')+teacher(590,650,1.05)),
     (760,True,say(60,36,['昔の呼び方が残ってるだけ。','今は「左」と「右」って','意味しかないよ。'],None,36)+g(pair,'translate(0,14)')+seal(210,735,.95)+teacher(570,735,1)),
     (580,True,say(60,40,['えっと、右が、かり…'],(230,190))+say(500,190,['逆、逆'],(580,306))+seal(230,555,1.4,pencil(330,214,16),'half')+teacher(590,555,.9,'happy')),
     (780,True,say(60,30,['「かりかた」の「り」は、左にはらう。','「かしかた」の「し」は、右ね。'],None,32)+g(kana(230,'り',BL,p('M250 380Q210 410 130 412M158 388L128 412L160 434',w=10,c=BL))+kana(570,'し',RD,p('M540 412Q610 412 680 384M650 372L682 384L664 414',w=10,c=RD)),'translate(0,44)')+say(270,496,['…あ、ほんとだ'],(400,612),34)+seal(400,765,.68,mood='open')),
     (880,True,say(60,34,['例えば、','ガス代を口座から払ったら、こう。'],None,34)+ledger(90,200,620,180,['ガス代','5,000円'],['普通預金','5,000円'],38)+say(110,412,['なんでガス代が左で、普通預金が右かは、','次の漫画で話すね。今は気にしなくて大丈夫。'],(570,580),28)+seal(230,850,.95)+teacher(570,850,1)),
     (700,True,say(50,36,['なんで同じ値段を2回書くんですか'],(190,370),34)+say(290,150,['複式簿記のルールで、','「何に使ったか」と','「どこから出たか」を','両方書くことになってるんだ。'],(590,408),28)+seal(200,670,1.15)+teacher(590,670,1)),
     (660,True,say(60,40,['これ、毎回手動で','選んで書くの？'],(230,370))+say(330,214,['ぼくは、このソフトに','書かせてるけど。'],(600,390),34)+melt(230,630,1.05)+teacher(610,630,.85)),
     (900,True,say(160,34,['領収書を入れると、','左と右を書いてくれる。'],None,36)+picture('app-card.png',70,200,660,431)+text(400,672,'「まるなげ会計」の画面。データは見本で、AI連携を使っている',22,'#51625d')+seal(230,880,.85,mood='star')+teacher(590,880,.8,'happy')),
     (230,False,text(400,90,'なんで預金が右なの？　の話は、次回',32,'#51625d')+text(400,165,'科目には、ホームがある',50)),
    ])
