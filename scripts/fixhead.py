from pathlib import Path
import sys
D = Path(sys.argv[1])
p = D / 'script.js'; s = p.read_text(encoding='utf-8')
a = "      else if (c.nodeType === 1 && c.tagName !== 'BR') walk(c); }); };"
assert a in s
s = s.replace(a, "      else if (c.nodeType === 1 && c.tagName !== 'BR' && !c.classList.contains('grad')) walk(c);\n"
                 "      else if (c.nodeType === 1 && c.classList.contains('grad')) { c.classList.add('gline'); c.style.setProperty('--ci', ci); ci += 6; } }); };")
start = s.index("$$('.magnet').forEach(b => {")
start = s.rfind('\n', 0, start) + 1
end = s.index("    });\n", start) + len("    });\n")
s = s[:start] + s[end:]
p.write_text(s, encoding='utf-8')
c = D / 'style.css'; t = c.read_text(encoding='utf-8')
t += '''
/* gradient line of a heading rises as one piece (splitting it into letters breaks the gradient) */
.split .gline { display: inline-block; opacity: 0; transform: translateY(.35em); transition: opacity .7s var(--ease), transform .8s var(--ease); transition-delay: calc(var(--ci) * 18ms + var(--d, 0s)); }
.split.in .gline { opacity: 1; transform: none; }
.btn { transform: none !important; }
'''
c.write_text(t, encoding='utf-8')
print('magnet handlers left:', s.count("'.magnet'"))
