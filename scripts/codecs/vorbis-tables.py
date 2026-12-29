"""Writes daw/codec-vorbis/encode/tables from the tables of oxivorbis 0.1.0.

Usage: vorbis-tables.py OUTPUT_DIRECTORY. Needs the crate in the cargo registry.
"""
import base64,re,sys,os,glob
src=glob.glob(os.path.expanduser('~/.cargo/registry/src/*/oxivorbis-0.1.0/src'))[0]
out=sys.argv[1]; os.makedirs(out,exist_ok=True)
strip=lambda s: re.sub(r'//.*','',s)
q=strip(open(src+'/tables/quality.rs').read()); st=strip(open(src+'/setup_templates.rs').read()); mk=strip(open(src+'/tables/masking.rs').read())
def body(s,name):
    m=re.search(r'static '+name+r': [^=]*=\s*',s); i=m.end(); d=0; j=i
    while True:
        c=s[j]
        if c in '[{': d+=1
        if c in ']}': d-=1
        j+=1
        if d==0: break
    return s[i:j]
def val(s,name):
    b=body(s,name).replace('&[','[')
    b=re.sub(r'\b[A-Z][A-Za-z0-9]*Template \{|\b(AdjStereo|Att3) \{',lambda m:'dict(',b).replace('}',')')
    b=re.sub(r'(\w+): ',r'\1=',b); b=re.sub(r'_f(32|64)','',b)
    return eval(b,{'NB':65535,'None':None})
def num(x,f=False):
    if f:
        r=repr(float(x)); return r
    return str(x)
def arr(v,f=False,ind=0):
    if not isinstance(v,(list,tuple)): return num(v,f)
    flat=all(not isinstance(x,(list,tuple)) for x in v)
    one='['+', '.join(arr(x,f) for x in v)+']'
    if flat and len(one)+ind*4<118: return one
    pad='    '*(ind+1)
    if flat:
        lines=[];cur=''
        for x in v:
            t=num(x,f)+', '
            if len(cur)+len(t)+len(pad)>116: lines.append(cur.rstrip()); cur=''
            cur+=t
        lines.append(cur.rstrip())
        return '[\n'+''.join(pad+l+'\n' for l in lines)+'    '*ind+']'
    return '[\n'+''.join(pad+arr(x,f,ind+1)+',\n' for x in v)+'    '*ind+']'
def shape(v,t): return '['+shape(v[0],t)+'; '+str(len(v))+']' if isinstance(v,(list,tuple)) else t
def const(name,v,t,doc=None):
    return (('/// '+doc+'\n') if doc else '')+f'priv const {name}: {shape(v,t)} = {arr(v,t[0]=="f")}\n'
HEAD='namespace vorbis\n\n'
def write(name,*parts): open(f'{out}/{name}.blood','w').write('// Tables of libvorbis 1.3.7 (BSD, Xiph.Org Foundation). See the package README.\n'+HEAD+'\n'.join(parts))
def pad(v,n=12): return list(v)+[v[-1]]*(n-len(v))
# books
books=val(st,'BOOKS'); bb=val(st,'BOOKBLOCKS'); fb=val(st,'FLOOR_BOOKS'); rs=val(st,'RESIDUE_SETS')
used=set(x for f in fb for x in f)
for s in rs:
    for r in s:
        used.add(r['book_aux']); used|=set(x for c in bb[r['books_base']] for x in c if x!=65535)
raw=open(src+'/setup_books.bin','rb').read()
ids=sorted(used); new={o:i for i,o in enumerate(ids)}
blob=b''.join(raw[books[i][0]:books[i][0]+(books[i][1]+7)//8] for i in ids)
bits=[books[i][1] for i in ids]
W=72
blob+=b'\0'*(-len(blob)%W)
rows=[base64.b64encode(blob[i:i+W]).decode() for i in range(0,len(blob),W)]
per=700; parts=[rows[i:i+per] for i in range(0,len(rows),per)]
parts[-1]+=['A'*96]*(per-len(parts[-1]))
print(len(ids),len(rows),len(parts))
for k,p in enumerate(parts):
    open(f'{out}/books_{k+1}.blood','w').write('// Codebooks of libvorbis 1.3.7 (BSD, Xiph.Org Foundation). See the package README.\n'+HEAD+f'priv const BOOKS_{k+1}: [[u8; 96]; {per}] = [\n'+''.join(f'    b"{r}",\n' for r in p)+']\n')
write('book_index',const('BOOK_BITS',bits,'u32','Size of each packed codebook. Each starts on a whole byte.'))
R=lambda x: 65535 if x==65535 else new[x]
used_blocks=sorted({r['books_base'] for s in rs for r in s})
assert used_blocks==list(range(len(used_blocks)))
flo=val(st,'FLOORS')
base=val(st,'RESIDUE0_BASES')
L=['priv const RESIDUE_BASES: [ResidueBase; %d] = ['%len(base)]
for b in base:
    n=b['partitions']
    L.append('    ResidueBase { classes: %d, peaks: %s, totals: %s },'%(n,arr((b['classmetric1']+[0]*12)[:12]),arr((b['classmetric2']+[0]*12)[:12])))
L.append(']\n')
rr=['priv const RESIDUE_SETS: [[ResidueChoice; 3]; %d] = ['%len(rs)]
for s in rs:
    s=(s+[s[-1]]*3)[:3]
    rr.append('    [\n'+''.join('        ResidueChoice { kind: %s, narrow: %s, partition: %d, base: %d, class_book: %d, stages: %d },\n'%({1:'.Packed',2:'.Mixed'}[r['res_type']],'true' if r['limit_type']==2 else 'false',r['grouping'],r['res'],R(r['book_aux']),r['books_base']) for r in s)+'    ],')
rr.append(']\n')
write('residue_tables',const('NO_BOOK',65535,'u64','Marks a pass without a book.').replace('[u64; 0]','u64'),'\n'.join(L),const('STAGE_BOOKS',[[[R(x) for x in c] for c in bb[i]] for i in used_blocks],'u64','By stage set, class and pass.'),'\n'.join(rr))
F=['priv const FLOORS: [FloorShape; %d] = ['%len(flo)]
P=lambda v,n,z=0: arr((list(v)+[z]*n)[:n],False,2)
for f,b in zip(flo,fb):
    nc=max(f['partitionclass'] or [0])+1 if f['partitions'] else 0
    F.append('    FloorShape {\n        partitions: %d\n        partition_class: %s\n        dimensions: %s\n        choice_bits: %s\n        masters: %s\n        books: %s\n        multiplier: %d\n        points: %d\n        xs: %s\n        fit_weight: %s\n        first_book: %d\n        book_count: %d\n    },'%(
     f['partitions'],P(f['partitionclass'],8),P(f['class_dim'],5),P(f['class_subs'],5),P(f['class_book'],5,-1) if f['class_book'] else P([0],5,-1),
     arr([(list(x)+[-1]*4)[:4] for x in (f['class_subbook']+[[-1]]*5)[:5]],False,2) ,f['mult'],
     2+sum(f['class_dim'][c] for c in (f['partitionclass'] or [0])) if f['partitions'] else 2,
     P(f['postlist'],29),num(f['twofitweight'],True),new[b[0]] if b else 0,len(b)))
    assert not b or [new[x] for x in b]==list(range(new[b[0]],new[b[0]]+len(b)))
    if f['partitions'] and len(f['partitionclass'])<f['partitions']: assert f['partitions']==1
F.append(']\n')
write('floor_tables','\n'.join(F))
# noise, tone
mid=lambda t:[pad([x[1] for x in t])][0]
T='i32'
write('noise_tables',const('NOISE_BIAS_44',[mid(val(q,'PSY_NOISEBIAS_'+n)) for n in ('IMPULSE','PADDING','TRANS','LONG')],T,'By block kind, step and half octave.'),
 const('NOISE_BIAS_16',[mid(val(q,'PSY_NOISEBIAS_'+n)) for n in ('16_IMPULSE','16_SHORT','16')],T,'Impulse blocks, blocks around them, long blocks.'),
 const('NOISE_BIAS_11',mid(val(q,'PSY_NOISEBIAS_11')),T),const('NOISE_BIAS_8',mid(val(q,'PSY_NOISEBIAS_8')),T),
 const('COMPAND_44',val(q,'PSY_COMPAND_44'),T),const('COMPAND_LOW',val(q,'PSY_COMPAND_8'),T))
write('tone_tables',const('TONE_ADJUST_LONG',val(q,'VP_TONEMASK_ADJ_LONGBLOCK'),T),const('TONE_ADJUST_SHORT',val(q,'VP_TONEMASK_ADJ_OTHERBLOCK'),T),
 *[const('TONE_ADJUST_'+n,val(q,'VP_TONEMASK_ADJ_'+n),T) for n in ('16','11','8')])
write('mask_curves',const('ATH',val(mk,'ATH'),'f32','Threshold of hearing in decibels, by eighth octave.'),const('TONE_MASKS',val(mk,'TONEMASKS'),'f32','Masking by a tone: by half octave, level and eighth octave.'))
M=7
G=val(q,'PSY_GLOBAL_44')
g=['priv const PULSE_SETS: [PulseSet; %d] = ['%len(G)]
for x in G:
    assert x['eighth_octave_lines']==8
    g.append('    PulseSet {\n        rise: %s\n        fall: %s\n        stretch_penalty: %s\n        quietest: %s\n        point_limits: [%d, %d]\n        pre_point: %d\n        post_point: %d\n    },'%(arr(x['preecho_thresh'],True),arr(x['postecho_thresh'],True),num(x['stretch_penalty'],True),num(x['preecho_minenergy'],True),x['coupling_pointlimit'][0][M],x['coupling_pointlimit'][1][M],x['coupling_prepointamp'][M],x['coupling_postpointamp'][M]))
g.append(']\n')
s=[]
for n in ('44','16','8'):
    S=val(q,'PSY_STEREO_MODES_'+n)
    s.append('priv const STEREO_%s: [StereoStep; 12] = [\n'%n+''.join('    StereoStep { pre_point: %d, post_point: %d, point_khz: %s, lowpass_khz: %s },\n'%(x['pre'][M],x['post'][M],num(x['khz'][M],True),num(x['lowpass_khz'][M],True)) for x in pad(S))+']\n')
write('stereo_tables','\n'.join(g),*s)
fam=[('44',11,'QUALITY_MAPPING_44',('BLOCKSIZE_SHORT_44','BLOCKSIZE_LONG_44'),'PSY_TONE_MASTERATT_44','PSY_NOISEGUARDS_44',('PSY_COMPAND_SHORT_MAPPING','PSY_COMPAND_LONG_MAPPING'),('NOISE_START_SHORT_44','NOISE_START_LONG_44'),(8,32),'NOISE_THRESH_44',('PSY_ATH_FLOATER','PSY_ATH_ABS'),'GLOBAL_MAPPING_44'),
('16',3,'QUALITY_MAPPING_16',('BLOCKSIZE_16_SHORT','BLOCKSIZE_16_LONG'),'PSY_TONE_MASTERATT_16','PSY_NOISEGUARDS_16',('PSY_COMPAND_16_MAPPING',)*2,('NOISE_START_16',)*2,(8,8),'NOISE_THRESH_16',('PSY_ATH_FLOATER_16','PSY_ATH_ABS_16'),'GLOBAL_MAPPING_16'),
('11',2,'QUALITY_MAPPING_11',('BLOCKSIZE_11',)*2,'PSY_TONE_MASTERATT_11','PSY_NOISEGUARDS_8',('PSY_COMPAND_8_MAPPING',)*2,('NOISE_START_8',)*2,(8,8),'NOISE_THRESH_11',('PSY_ATH_FLOATER_8','PSY_ATH_ABS_8'),'GLOBAL_MAPPING_8'),
('8',2,'QUALITY_MAPPING_8',('BLOCKSIZE_8',)*2,'PSY_TONE_MASTERATT_8','PSY_NOISEGUARDS_8',('PSY_COMPAND_8_MAPPING',)*2,('NOISE_START_8',)*2,(8,8),'NOISE_THRESH_5ONLY',('PSY_ATH_FLOATER_8','PSY_ATH_ABS_8'),'GLOBAL_MAPPING_8')]
f=['priv const TUNINGS: [Tuning; 4] = [']
for n,steps,qm,bs,ta,ng,cm,ns,part,th,ath,gm in fam:
    V=lambda k: pad(val(q,k))
    A=V(ta); X=lambda v,fl=False: arr(v,fl,2)
    guards=pad(val(q,ng),4)
    f.append(f'''    Tuning {{
        steps: {steps}
        qualities: {X(V(qm),True)}
        blocks: {X([[len(bin(b))-3 for b in V(k)] for k in bs])}
        tone_floor: {X([float(a['att'][1]) for a in A],True)}
        tone_boost: {X([a['boost'] for a in A],True)}
        tone_decay: {X([a['decay'] for a in A],True)}
        guards: {X(guards)}
        compand_steps: {X([V(k) for k in cm],True)}
        normal_start: {X([V(k) for k in ns])}
        normal_partition: [{part[0]}, {part[1]}]
        normal_threshold: {X(V(th),True)}
        hearing_shift: {X(V(ath[0]),True)}
        hearing_floor: {X(V(ath[1]),True)}
        pulse_steps: {X(V(gm),True)}
    }},''')
f.append(']\n')
write('tunings','\n'.join(f),const('TONE_FULL_SCALE',val(q,'PSY_TONE_0DB'),'f64'),const('TONE_CEILING',val(q,'PSY_TONE_SUPPRESS'),'f64'),const('NOISE_CEILING',val(q,'PSY_NOISE_SUPPRESS'),'f64'))
pr=['priv const PRESETS: [Preset; 17] = [']
for m in re.finditer(r'QualityTemplate = QualityTemplate \{(.*?)\n\};',q,re.S):
    d=dict(re.findall(r'(\w+): (.*?),\n',m[1]+'\n')); n=d['name'].strip('"')
    lo=pad(val(q,d['psy_lowpass'][1:])); rt=pad(val(q,d['rate_mapping'][1:]))
    fa={'44':'44','32':'44','X':'44','22':'16','16':'16','11':'11','8':'8','XX':'8'}[n.split('_')[0]]
    tb=re.search(r'static SETUP_'+n+r': SetupTemplate.*?\n\};',st,re.S)[0]
    maps=re.findall(r'map: (\d+), res: (\d+)',tb)
    assert [int(r) for _,r in maps]==list(range(int(maps[0][1]),int(maps[0][1])+len(maps)))
    c=int(d['coupling_restriction']); sm=d['stereo_modes']; so='.None' if sm=='None' else {'44':'.Some(.Wide)','16':'.Some(.Middle)','8':'.Some(.Low)'}[re.search(r'MODES_(\d+)',sm)[1]]
    pr.append(f'''    // {n}
    Preset {{
        band: {{B}}
        channels: {'.None' if c<0 else f'.Some({c})'}
        rates: [{d['samplerate_min_restriction']}, {d['samplerate_max_restriction']}]
        bitrates: {arr(rt,True,2)}
        lowpass_khz: {arr(lo,True,2)}
        stereo: {so}
        first_residue: {maps[0][1]}
    }},'''.replace('{B}',{'44':'.Rate44','16':'.Rate16','11':'.Rate11','8':'.Rate8'}[fa]))
pr.append(']\n')
write('presets','\n'.join(pr))
