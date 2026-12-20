"""Subset an Inter TTF for plot (Latin, no hinting, no layout tables).
Usage: python3 scripts/subset_font.py Inter-Regular.ttf fonts/Inter-Regular-subset.ttf
Requires fontTools: pip install fonttools
"""
import sys
from fontTools import subset
from fontTools.ttLib import TTFont
src,dst=sys.argv[1:3]
uni=list(range(0x20,0x7f))+list(range(0xa0,0x100))+[0x2013,0x2014,0x2018,0x2019,0x201c,0x201d,0x2022,0x2026,0x2212,0x2264,0x2265,0x2248,0x221e,0x3bc,0x394,0x3c3,0x3c0,0x2190,0x2192]
o=subset.Options(); o.hinting=False; o.layout_features=[]; o.glyph_names=False; o.notdef_outline=True; o.name_IDs=[0,1,2,3,4,5,6,13,14]; o.drop_tables+=['GPOS','GSUB','GDEF','kern','STAT','fvar','gvar','avar','HVAR','MVAR','DSIG','cvt ','fpgm','prep','gasp','post']; o.legacy_kern=False
f=TTFont(src); s=subset.Subsetter(o); s.populate(unicodes=uni); s.subset(f)
f.save(dst); print(dst, len(open(dst,'rb').read()), sorted(f.keys()))
