// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific contributions by JJ(João).
// Build-time version of the original cadence200.rs host image renderer.
use std::path::Path;
use rusttype::{Font, Point, Scale};
const W:usize=1440;
const H:usize=960;
const SCALE:usize=3;
pub fn render(root:&Path)->Vec<u8> {
    let mut pixels=vec![0u8;W*H*4];
    for p in pixels.chunks_exact_mut(4){p.copy_from_slice(&[15,16,21,255]);}
    for (x,y,w,h) in [(36usize,112usize,408usize,60usize),(36,198,408,60)] {
        let (x,y,w,h)=(x*SCALE,y*SCALE,w*SCALE,h*SCALE);
        for py in y..y+h {for px in x..x+w {
            let border=px<x+SCALE || px>=x+w-SCALE || py<y+SCALE || py>=y+h-SCALE;
            let color=if border {[106,51,60,255]} else {[31,29,36,255]};
            pixels[(py*W+px)*4..(py*W+px)*4+4].copy_from_slice(&color);
        }}
    }
    let title=Font::try_from_vec(std::fs::read(root.join("touchHLE_fonts/LiberationSerif-Bold.ttf")).unwrap()).unwrap();
    let label=Font::try_from_vec(std::fs::read(root.join("touchHLE_fonts/LiberationSans-Regular.ttf")).unwrap()).unwrap();
    let mut draw=|font:&Font,text:&str,y:f32,size:f32,color:[u8;3]| {
        let scale=Scale::uniform((size*SCALE as f32)*1.125);
        let mut xmin=0.0f32;let mut xmax=0.0f32;
        for glyph in font.layout(text,scale,Point{x:0.0,y:0.0}) {
            let position=glyph.position();let metrics=glyph.unpositioned().h_metrics();
            let min=position.x.min(position.x+metrics.left_side_bearing);
            let max=position.x+metrics.advance_width;
            xmin=xmin.min(min).min(max);xmax=xmax.max(min).max(max);
        }
        let width=xmax.ceil()-xmin.floor();
        let baseline=y*SCALE as f32+font.v_metrics(scale).ascent;
        for glyph in font.layout(text,scale,Point{x:240.0*SCALE as f32-width/2.0,y:baseline}) {
            let Some(bounds)=glyph.pixel_bounding_box() else {continue;};
            glyph.draw(|gx,gy,a| {
                let (px,py)=(bounds.min.x+gx as i32,bounds.min.y+gy as i32);
                if !(0..W as i32).contains(&px)||!(0..H as i32).contains(&py){return;}
                let i=(py as usize*W+px as usize)*4;
                for c in 0..3 {pixels[i+c]=(pixels[i+c] as f32*(1.0-a)+color[c] as f32*a) as u8;}
            });
        }
    };
    draw(&title,"DEVIL MAY CRY 4 REFRAIN",25.0,20.0,[242,239,237]);
    draw(&label,"GAMEPLAY SPEED",65.0,15.0,[202,132,139]);
    draw(&label,"13 Hz - Original",130.0,21.0,[244,242,240]);
    draw(&label,"26 Hz - Fast",216.0,21.0,[244,242,240]);
    draw(&label,"Move cursor  /  A: Confirm",284.0,12.0,[170,168,179]);
    pixels
}
pub fn generate(root:&Path,out:&Path) {
    let pixels=render(root);
    let mut runs=Vec::new();
    let mut i=0usize;
    while i<W*H {
        let color=&pixels[i*4..i*4+4];
        let mut count=1usize;
        while i+count<W*H && count<u16::MAX as usize && &pixels[(i+count)*4..(i+count)*4+4]==color {count+=1;}
        runs.extend_from_slice(&(count as u16).to_le_bytes());
        runs.extend_from_slice(color);i+=count;
    }
    let mut off=0;
    for run in runs.chunks_exact(6) {
        let count=u16::from_le_bytes([run[0],run[1]]) as usize;
        assert!(count>0);
        for _ in 0..count {assert_eq!(&pixels[off..off+4],&run[2..6]);off+=4;}
    }
    assert_eq!(off,pixels.len());
    assert!(runs.len()<pixels.len()/8);
    std::fs::write(out.join("cadence200.rle"),runs).unwrap();
}
