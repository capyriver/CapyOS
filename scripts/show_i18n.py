import re, sys
for l in open(sys.argv[1], encoding='utf-8'):
    m = re.match(r'\s+"(.*?)" => \[(.*)\],', l)
    if m:
        v = re.findall(r'"((?:[^"\\]|\\.)*)"', m.group(2))
        print(m.group(1), '|', v[0], '|', v[4], '|', v[11], '|', v[12], '|', v[1])
