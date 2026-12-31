# Regenerate the static Arabic glyph atlas with Pillow + libraqm.
from PIL import ImageFont
from pathlib import Path
import re
root=Path('src/win')
labels=set(re.findall('"([^"\n]*[ء-ي][^"\n]*)"',(root/'draw.rs').read_text()))
labels.update(['تعذر إنشاء ملف التسجيل','فشل حفظ التسجيل'])
data=bytearray()
with open(root/'labels.rs','w') as f:
 print('fn glyph(s:&str)->Option<(i32,i32,&\'static [u8])>{ let data=include_bytes!("labels.bin"); match s{',file=f)
 for s in sorted(labels):
  size=23 if s=='صلاحيات المسؤول' else 16
  font=ImageFont.truetype('/usr/share/fonts/truetype/noto/NotoSansArabic-'+('Bold' if size>20 else 'Regular')+'.ttf',size)
  mask=font.getmask(s,mode='L',direction='rtl')
  w,h=mask.size
  start=len(data);data.extend(bytes(mask))
  print(f'"{s}"=>Some(({w},{h},&data[{start}..{len(data)}])),',file=f)
 print('_=>None}}',file=f)
(root/'labels.bin').write_bytes(data)
