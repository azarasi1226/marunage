"""漫画を描く。縦読みの漫画と、4コマ。描き方は docs/marketing/comic.html。 実行: python3 tools/draw_comic.py"""
import os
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
    """縦読みの漫画。panels は上から (高さ, 背景, 枠を付けるか, 絵)。幅は800"""
    y=0; s=''
    for h,bg,frame,body in panels:
        s+=f'<svg y="{y}" width="800" height="{h}" viewBox="0 0 800 {h}">'+(f'<rect x="24" y="4" width="752" height="{h-8}" rx="8" fill="{bg}" stroke="{D}" stroke-width="6"/>' if frame else f'<rect width="800" height="{h}" fill="{bg}"/>')+body+'</svg>'; y+=h+44
    y-=44
    open(f'docs/marketing/images/comic/{name}.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 {y}"><rect width="800" height="{y}" fill="#fff"/>{s}</svg>\n')
def kana(x,c,color,d): return f'<text x="{x}" y="330" font-size="220" text-anchor="middle" {FONT} fill="{color}">{c}</text>'+d

if __name__=='__main__':
    BL,RD='#1f6fb2','#c23a30'
    rays=''.join(f'<path d="M400 420L{x} {y}L{u} {v}Z" fill="#ffd9d4"/>' for x,y,u,v in[(0,0,110,0),(250,0,380,0),(540,0,660,0),(800,60,800,190),(800,330,800,460),(0,170,0,300),(0,440,0,560),(120,640,260,640),(480,640,620,640)])
    scroll('debit-credit-scroll',[
     (620,'#d8edfa',False,text(400,96,'借方・貸方って何？',56)+note(160,['フリーランス1年目、はじめての帳簿。'],30)+seal(400,590,1.35,laptop)),
     (560,'#e9e3f7',True,say(70,44,['えーっと、ガス代は…'],(300,230))+ledger(420,190,320,120,['？'],['？'],38)+seal(250,530,1.1,mood='worry')),
     (640,'#fff',False,rays+say(150,30,['だれに、なにを','借りたの！？'],(400,246),52)+seal(400,610,1.4,mood='wow')),
     (600,'#fff0c9',True,say(60,44,['「借りる」って意味は、','忘れていいよ。'],(470,262))+say(60,240,['え、いいの！？'],(170,352),32)+seal(190,560,.85,mood='wow')+teacher(560,570,1.15)),
     (560,'#fff0c9',True,note(74,['左と右の、ただの名前。'],40)+f'<rect x="70" y="120" width="320" height="380" rx="20" fill="#e3f0fa"/><rect x="410" y="120" width="320" height="380" rx="20" fill="#fbe6e3"/>'+text(230,250,'左',110,BL)+text(570,250,'右',110,RD)+text(230,360,'借方',60)+text(570,360,'貸方',60)+text(230,430,'かりかた',34)+text(570,430,'かしかた',34)),
     (640,'#fff0c9',True,say(70,40,['ひらがなの、はらう向きで覚えよう。'],None,34)+kana(230,'り',BL,p('M250 380Q210 410 130 412M158 388L128 412L160 434',w=10,c=BL))+kana(570,'し',RD,p('M540 412Q610 412 680 384M650 372L682 384L664 414',w=10,c=RD))+text(230,490,'かりかた は 左',36,BL)+text(570,490,'かしかた は 右',36,RD)+teacher(400,626,.5,'happy')),
     (760,'#e6f5c8',True,text(400,78,'例1　ガス代5,000円を払った',38)+ledger(90,120,620,190,['ガス代','5,000円'],['普通預金','5,000円'],38)+text(245,360,'使ったもの',32,BL)+text(555,360,'払ったお金',32,RD)+say(210,388,['お金が減ったら、右！'],(540,500),34)+seal(210,730,.85,mood='open')+teacher(570,730,.95,'happy')),
     (760,'#e6f5c8',True,text(400,78,'例2　売上10万円が入った',38)+ledger(90,120,620,190,['普通預金','100,000円'],['売上','100,000円'],38)+text(245,360,'増えたお金',32,BL)+text(555,360,'その理由',32,RD)+say(110,388,['お金が増えたら、左！'],(240,508),34)+seal(230,730,1,mood='star')+teacher(590,730,.85,'happy')),
     (380,'#1f3f4d',False,text(400,110,'お金が',44,'#fff')+text(400,190,'増えたら左、減ったら右。',54,'#ffe27a')+text(400,280,'左と右は、いつも同じ金額になる。',36,'#fff')),
     (560,'#e9e3f7',True,say(80,44,['わかった！','…で、これを毎回書くの？'],(400,250))+seal(400,530,1.25,mood='half')),
     (620,'#ffe3e0',True,say(400,40,['まるなげすれば','いいよ。'],(600,238))+teacher(590,590,.95,'happy')+seal(210,590,.95,mood='happy')+ball(210,310,1.1)+p('M150 372q-14-22-10-48M270 372q14-22 10-48',w=6)),
     (640,'#d8edfa',False,g(side(W,'sleep','#eef4f7')+rc(300,196,18,.62)+rc(252,146,-14,.55)+p('M184 92h22l-22 22h22M222 62h16l-16 16h16',w=5,c='#7d6fae'),'translate(130,-70) scale(1.35)')+text(400,430,'まとめ',40)+note(490,['借方は左、貸方は右。','お金が増えたら左、減ったら右。','左と右は、同じ金額。'],34)),
    ])
    save('debit-credit','借方・貸方って何？',[
     ('#d8edfa',ledger(40,44,300,104,['？'],['？'],32)+seal(210,452,.86,mood='worry')+bubble(590,28,['借方…？','貸方…？','だれに、なにを','借りたの！？'],(320,318))),
     ('#fff0c9',ledger(176,44,262,104,['左'],['右'],34)+teacher(310,456,.8)+bubble(598,24,['「借りる」って','意味は、','忘れていいよ。'],(402,330),24)+bubble(154,24,['左が借方、','右が貸方。','それだけ！'],(218,330),24)),
     ('#e6f5c8',ledger(40,34,380,126,['ガス代','5,000円'],['普通預金','5,000円'],23)+seal(150,456,.6,mood='star')+teacher(490,456,.6,'happy')+bubble(598,24,['ガス代なら、','左に使ったもの、','右に払ったお金。'],(500,304),24)+bubble(318,196,['おお〜！'],(222,372))),
     ('#ffe3e0',seal(470,452,.72,mood='half')+bubble(598,26,['で、これを','毎回','書くの…？'],(476,284))+teacher(160,452,.72,'happy')+bubble(290,26,['まるなげ','すればいいよ。'],(200,284))+ball(316,330,.7)+p('M348 318Q364 310 376 314M350 338Q366 334 378 340',w=4)),
    ])
