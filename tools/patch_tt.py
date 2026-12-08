from pathlib import Path
import re
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
BS=chr(92)
def stmt_end(s,i):
    k=i; stack=[]
    while k<len(s):
        c=s[k]
        if stack and stack[-1]=='`':
            if c==BS: k+=2; continue
            if c=='`': stack.pop(); k+=1; continue
            if c=='$' and s[k+1]=='{': stack.append('{'); k+=2; continue
            k+=1; continue
        if stack and stack[-1] in ("'",'"'):
            if c==BS: k+=2; continue
            if c==stack[-1]: stack.pop()
            k+=1; continue
        if c in ("'",'"','`'): stack.append(c); k+=1; continue
        if c in '({[': stack.append(c); k+=1; continue
        if c in ')}]':
            if stack: stack.pop()
            else: return k
            k+=1; continue
        if c==';' and not stack: return k
        k+=1
    return k
out=[]; pos=0; n=0
for m in re.finditer(r'([\w.]+)\.innerHTML = ',s):
    if m.start()<pos: continue
    e=stmt_end(s,m.end())
    out.append(s[pos:m.start()]); out.append('setH(%s, %s)'%(m.group(1),s[m.end():e])); pos=e; n+=1
out.append(s[pos:]); s=''.join(out)
anchor="  const send = s => { try { host && host.postMessage(s); } catch (e) {} };"
assert anchor in s
s=s.replace(anchor,anchor+"""
  /* youtube.com enforces Trusted Types: HTML goes through our own policy */
  let TTP = null; try { if (window.trustedTypes && trustedTypes.createPolicy) TTP = trustedTypes.createPolicy('nbstage', { createHTML: x => x }); } catch (e) { try { TTP = trustedTypes.createPolicy('nbstage' + Math.random().toString(36).slice(2), { createHTML: x => x }); } catch (e2) {} }
  const setH = (e, x) => { e.innerHTML = TTP ? TTP.createHTML(x) : x; };""")
s=s.replace(''' loading="lazy" onerror="this.style.visibility='hidden'">''',' loading="lazy">')
p.write_text(s,encoding='utf-8',newline='\n'); print('replaced',n)
