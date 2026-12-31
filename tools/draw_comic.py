"""4コマ漫画を描く。描き方は docs/marketing/comic.html。 実行: python3 tools/draw_comic.py"""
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

if __name__=='__main__':
    save('debit-credit','借方・貸方って何？',[
     ('#d8edfa',ledger(40,44,300,104,['？'],['？'],32)+seal(210,452,.86,mood='worry')+bubble(590,28,['借方…？','貸方…？','だれに、なにを','借りたの！？'],(320,318))),
     ('#fff0c9',ledger(176,44,262,104,['左'],['右'],34)+teacher(310,456,.8)+bubble(598,24,['「借りる」って','意味は、','忘れていいよ。'],(402,330),24)+bubble(154,24,['左が借方、','右が貸方。','それだけ！'],(218,330),24)),
     ('#e6f5c8',ledger(40,34,380,126,['ガス代','5,000円'],['普通預金','5,000円'],23)+seal(150,456,.6,mood='star')+teacher(490,456,.6,'happy')+bubble(598,24,['ガス代なら、','左に使ったもの、','右に払ったお金。'],(500,304),24)+bubble(318,196,['おお〜！'],(222,372))),
     ('#ffe3e0',seal(470,452,.72,mood='half')+bubble(598,26,['で、これを','毎回','書くの…？'],(476,284))+teacher(160,452,.72,'happy')+bubble(290,26,['まるなげ','すればいいよ。'],(200,284))+ball(316,330,.7)+p('M348 318Q364 310 376 314M350 338Q366 334 378 340',w=4)),
    ])
