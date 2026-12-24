#!/usr/bin/env python3
"""Generate VehicleUke's small opaque material sprites and standalone preview data."""
import base64
import json
import math
import struct
import shutil
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'native/vehicleuke/assets/vehicleuke/textures/gui/car'
PREVIEW = ROOT / 'docs/vehicleuke'


def png(path, width, height, pixel):
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            raw.extend(pixel(x, y))
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data) & 0xffffffff)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(bytes(raw), 9)) + chunk(b'IEND', b''))


def gray(value):
    return (value, value, value, 255)


FONT = {
    '0': ['111','101','101','101','111'], '1': ['010','110','010','010','111'],
    '2': ['111','001','111','100','111'], '3': ['111','001','111','001','111'],
    '4': ['101','101','111','001','001'], '5': ['111','100','111','001','111'],
    '6': ['111','100','111','101','111'], '7': ['111','001','010','010','010'],
    '8': ['111','101','111','101','111'], '9': ['111','101','111','001','111'],
    'U': ['101','101','101','101','111'], 'K': ['101','101','110','101','101'],
    'E': ['111','100','110','100','111'], 'F': ['111','100','110','100','100'],
    'R': ['110','101','110','101','101'], 'P': ['110','101','110','100','100'],
    'M': ['101','111','111','101','101'], 'H': ['101','101','111','101','101'],
}


def text(pixels, x, y, word, color, scale=1):
    for i, ch in enumerate(word):
        for dy, row in enumerate(FONT.get(ch, [])):
            for dx, v in enumerate(row):
                if v == '1':
                    for sy in range(scale):
                        for sx in range(scale):
                            xx=x+i*4*scale+dx*scale+sx; yy=y+dy*scale+sy
                            if 0 <= xx < len(pixels[0]) and 0 <= yy < len(pixels): pixels[yy][xx]=color


def line(pixels, a, b, color):
    x0,y0=a; x1,y1=b; dx=abs(x1-x0); sx=1 if x0<x1 else -1; dy=-abs(y1-y0); sy=1 if y0<y1 else -1; err=dx+dy
    while True:
        if 0<=x0<len(pixels[0]) and 0<=y0<len(pixels): pixels[y0][x0]=color
        if x0==x1 and y0==y1: break
        e=2*err
        if e>=dy: err+=dy; x0+=sx
        if e<=dx: err+=dx; y0+=sy


def write_grid(path, grid):
    png(path,len(grid[0]),len(grid),lambda x,y:grid[y][x])


def item_icon():
    grid=[[(0,0,0,0) for _ in range(16)] for _ in range(16)]
    outline=(22,28,38,255); red=(198,48,59,255); light=(238,83,82,255); dark=(120,28,46,255)
    window=(114,200,222,255); window_dark=(50,111,147,255); rubber=(29,35,44,255); rim=(166,184,192,255)
    for y in range(5,12):
        for x in range(1,15):
            if (y==5 and 4<=x<=11) or (y==6 and 3<=x<=12) or (y==7 and 2<=x<=13) or y>=8:
                grid[y][x]=outline
    for y in range(6,11):
        for x in range(2,14):
            if (y==6 and 4<=x<=11) or (y==7 and 3<=x<=12) or y>=8:
                grid[y][x]=red
    for x in range(4,12): grid[6][x]=window_dark
    for x in range(4,11): grid[7][x]=window
    for x in range(4,12): grid[8][x]=light
    for x in (3,7,11): grid[8][x]=outline
    for x in range(2,14): grid[10][x]=dark
    for x in (2,3,12,13): grid[9][x]=light
    for x in (1,2): grid[9][x]=(251,222,153,255)
    for x in (13,14): grid[9][x]=(250,112,97,255)
    for x in (3,11):
        for y in (11,12):
            for dx in range(-1,2): grid[y][x+dx]=rubber
        grid[11][x]=rim
    grid[12][3]=grid[12][11]=outline
    write_grid(ASSETS.parent.parent/'item/car.png',grid)


def assets():
    item_icon()
    png(ASSETS/'paint.png',16,16,lambda x,y: gray(246 + int(8*math.sin((x+y)*0.37)) if (x+y)%7 else 255))
    png(ASSETS/'tire.png',16,16,lambda x,y: gray(238 + ((x*13+y*7)%13) + (4 if (x+y)%5==0 else 0)))
    png(ASSETS/'metal.png',16,16,lambda x,y: gray(230+int(24*max(0,math.cos((x-y)*0.25)))))
    png(ASSETS/'upholstery.png',16,16,lambda x,y: gray(238 if (x%4==0 or y%4==0) else 250))
    png(ASSETS/'carpet.png',16,16,lambda x,y: gray(222+((x*17+y*11+x*y)%24)))
    png(ASSETS/'dashboard.png',16,16,lambda x,y: gray(237+((x*11+y*3)%12)))
    png(ASSETS/'lamp.png',16,16,lambda x,y: gray(245 if 3<=x<=12 and 3<=y<=12 else 230))
    plate=[[(222,230,232,255) for _ in range(32)] for _ in range(16)]
    for x in range(32): plate[0][x]=plate[15][x]=(45,53,60,255)
    for y in range(16): plate[y][0]=plate[y][31]=(45,53,60,255)
    for y in range(2,14): plate[y][2]=(193,41,52,255)
    text(plate,9,5,'UKE',(30,37,43,255),1)
    write_grid(ASSETS/'plate.png',plate)
    for kind in ['speed','tach','fuel']:
        grid=[[(46,53,61,255) for _ in range(32)] for _ in range(32)]
        for y in range(32):
            for x in range(32):
                d=math.hypot(x-15.5,y-15.5)
                if d<=13.8: grid[y][x]=(66,78,87,255)
                if d<=12.7: grid[y][x]=(43,53,62,255)
                if d<=11.8: grid[y][x]=(39,49,58,255)
        for i in range(11):
            a=math.pi*0.12+math.pi*1.76*i/10
            x1=round(15.5+10*math.cos(a)); y1=round(15.5-10*math.sin(a)); x2=round(15.5+12*math.cos(a)); y2=round(15.5-12*math.sin(a)); line(grid,(x1,y1),(x2,y2),(218,228,232,255))
        if kind=='speed': text(grid,5,22,'0',(218,228,232,255)); text(grid,13,4,'80',(218,228,232,255)); text(grid,20,22,'120',(218,228,232,255))
        elif kind=='tach': text(grid,5,22,'0',(218,228,232,255)); text(grid,13,4,'4',(218,228,232,255)); text(grid,23,22,'8',(218,228,232,255))
        else: text(grid,5,22,'E',(218,228,232,255)); text(grid,23,22,'F',(218,228,232,255))
        write_grid(ASSETS/f'gauge_{kind}.png',grid)


def preview(json_path, output=PREVIEW):
    data=json.loads(Path(json_path).read_text())
    textures={}
    for material in data['materials']:
        name=material['texture']
        if name and name not in textures:
            source = (PREVIEW/'textures'/name) if name == 'huracan.png' else ASSETS/name
            if name == 'huracan.png' and not source.is_file():
                raw = (ROOT/'native/vehicleuke/assets/vehicleuke/model/huracan.rgba').read_bytes()
                assert len(raw) == 512*512*4
                png(source,512,512,lambda x,y: raw[(y*512+x)*4:(y*512+x)*4+4])
            textures[name]='data:image/png;base64,'+base64.b64encode(source.read_bytes()).decode()
    data['textures']=textures
    output=Path(output)
    output.mkdir(parents=True,exist_ok=True)
    (output/'textures').mkdir(parents=True,exist_ok=True)
    for source in ASSETS.glob('*.png'):
        shutil.copyfile(source,output/'textures'/source.name)
    atlas = output/'textures'/'huracan.png'
    source = PREVIEW/'textures'/'huracan.png'
    if source.is_file() and source.resolve() != atlas.resolve():
        shutil.copyfile(source,atlas)
    elif not atlas.is_file():
        raw = (ROOT/'native/vehicleuke/assets/vehicleuke/model/huracan.rgba').read_bytes()
        assert len(raw) == 512*512*4
        png(atlas,512,512,lambda x,y: raw[(y*512+x)*4:(y*512+x)*4+4])
    (output/'model.js').write_text('window.VEHICLEUKE_MODEL='+json.dumps(data,separators=(',',':'))+';\n')


if __name__=='__main__':
    if len(sys.argv)>1 and sys.argv[1]=='--preview':
        preview(sys.argv[2], sys.argv[4] if len(sys.argv)>4 and sys.argv[3]=='--output' else PREVIEW)
    else: assets()
