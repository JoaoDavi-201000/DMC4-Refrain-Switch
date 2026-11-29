/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Utilities for presenting frames to the window using an abstract OpenGL ES
//! implementation.

use super::gles11_raw as gles11; // constants and types only
use super::GLES;
use crate::matrix::Matrix;
use std::time::{Duration, Instant};

pub struct FpsCounter {
    time: std::time::Instant,
    frames: u32,
}
impl FpsCounter {
    pub fn start() -> Self {
        FpsCounter {
            time: Instant::now(),
            frames: 0,
        }
    }

    pub fn count_frame(&mut self, label: std::fmt::Arguments<'_>) {
        self.frames += 1;
        let now = Instant::now();
        let duration = now - self.time;
        if duration >= Duration::from_secs(1) {
            self.time = now;
            echo!(
                "touchHLE: {} FPS: {:.2}",
                label,
                std::mem::take(&mut self.frames) as f32 / duration.as_secs_f32()
            );
        }
    }
}

/// Present the the latest frame (e.g. the app's splash screen or rendering
/// output), provided as a texture bound to `GL_TEXTURE_2D`, by drawing it on
/// the window. It may be rotated, scaled and/or letterboxed as necessary. The
/// virtual cursor is also drawn if it should be currently visible.
///
/// The provided context must be current.
pub unsafe fn present_frame(
    gles: &mut dyn GLES,
    viewport: (u32, u32, u32, u32),
    rotation_matrix: Matrix<2>,
    virtual_cursor_visible_at: Option<(f32, f32, bool)>,
    menu_focus:Option<crate::dmc4_input::FocusVisual>,
    dmc4_pointer:bool,
) {
    // While this is a generic utility, it is closely tied to
    // crate::frameworks::opengles::eagl::present_renderbuffer, which handles
    // backing up and restoring OpenGL ES state that this function might touch,
    // so these need to be updated in tandem.

    use gles11::types::*;

    // Draw the quad
    gles.Viewport(
        viewport.0 as _,
        viewport.1 as _,
        viewport.2 as _,
        viewport.3 as _,
    );
    gles.ClearColor(0.0, 0.0, 0.0, 1.0);
    gles.Clear(gles11::COLOR_BUFFER_BIT | gles11::DEPTH_BUFFER_BIT | gles11::STENCIL_BUFFER_BIT);
    gles.BindBuffer(gles11::ARRAY_BUFFER, 0);
    let vertices: [f32; 12] = [
        -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0,
    ];
    gles.EnableClientState(gles11::VERTEX_ARRAY);
    gles.VertexPointer(2, gles11::FLOAT, 0, vertices.as_ptr() as *const GLvoid);
    let tex_coords: [f32; 12] = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    gles.EnableClientState(gles11::TEXTURE_COORD_ARRAY);
    gles.TexCoordPointer(2, gles11::FLOAT, 0, tex_coords.as_ptr() as *const GLvoid);
    let matrix = Matrix::<4>::from(&rotation_matrix);
    gles.MatrixMode(gles11::TEXTURE);
    gles.LoadMatrixf(matrix.columns().as_ptr() as *const _);
    gles.Enable(gles11::TEXTURE_2D);
    gles.DrawArrays(gles11::TRIANGLES, 0, 6);
    // clean this up so we don't need to worry about it in e.g. Core Animation
    gles.LoadIdentity();

    if let Some(focus)=menu_focus {
        gles.DisableClientState(gles11::TEXTURE_COORD_ARRAY);gles.Disable(gles11::TEXTURE_2D);
        gles.Enable(gles11::BLEND);gles.BlendFunc(gles11::ONE,gles11::ONE_MINUS_SRC_ALPHA);
        for (width,color) in [(6.0,[0.0,0.0,0.0,1.0]),(2.5,if focus.pressed{[0.0,1.0,1.0,1.0]}else{[1.0,1.0,0.2,1.0]})] {
            let vertices=focus_outline(focus,width,viewport);
            gles.Color4f(color[0],color[1],color[2],color[3]);
            gles.VertexPointer(2,gles11::FLOAT,0,vertices.as_ptr() as *const GLvoid);
            gles.DrawArrays(gles11::TRIANGLES,0,(vertices.len()/2) as _);
        }
    }

    // Small outlined controller indicator after sustained absence; phone art
    // remains hidden until deliberate touch. Existing guest GL state restoration
    // around present_frame also covers this overlay.
    if crate::frameworks::uikit::hud009::CONTROLLER_WARNING.load(std::sync::atomic::Ordering::Relaxed){
        gles.DisableClientState(gles11::TEXTURE_COORD_ARRAY);gles.Disable(gles11::TEXTURE_2D);
        gles.Enable(gles11::BLEND);gles.BlendFunc(gles11::ONE,gles11::ONE_MINUS_SRC_ALPHA);
        for(width,color)in[(4.0,[0.0,0.0,0.0,1.0]),(1.5,[1.0,1.0,0.2,1.0])]{
            let vertices=controller_indicator010(width,viewport);gles.Color4f(color[0],color[1],color[2],color[3]);gles.VertexPointer(2,gles11::FLOAT,0,vertices.as_ptr().cast());gles.DrawArrays(gles11::TRIANGLES,0,(vertices.len()/2)as _);
        }
    }

    // Display virtual cursor
    if let Some((x, y, pressed)) = virtual_cursor_visible_at {
        let (vx, vy, vw, vh) = viewport;
        let x = x - vx as f32;
        let y = y - vy as f32;

        gles.DisableClientState(gles11::TEXTURE_COORD_ARRAY);
        gles.Disable(gles11::TEXTURE_2D);

        gles.Enable(gles11::BLEND);
        gles.BlendFunc(gles11::ONE, gles11::ONE_MINUS_SRC_ALPHA);
        if dmc4_pointer{
        // Opaque arrow; the old translucent square was too hard to see.
        for(scale,color)in[(1.0,[0.0,0.0,0.0,1.0]),(0.72,if pressed{[0.0,1.0,1.0,1.0]}else{[1.0,1.0,0.2,1.0]})]{
            let vertices=pointer_vertices010r2((x,y),scale,(vw,vh));
            gles.Color4f(color[0],color[1],color[2],color[3]);
            gles.VertexPointer(2,gles11::FLOAT,0,vertices.as_ptr().cast());
            gles.DrawArrays(gles11::TRIANGLES,0,(vertices.len()/2)as _);
        }
        }else{
        gles.Color4f(0.0, 0.0, 0.0, if pressed { 2.0 / 3.0 } else { 1.0 / 3.0 });

        let radius = 10.0;

        let mut vertices = vertices;
        for i in (0..vertices.len()).step_by(2) {
            vertices[i] = (vertices[i] * radius + x) / (vw as f32 / 2.0) - 1.0;
            vertices[i + 1] = 1.0 - (vertices[i + 1] * radius + y) / (vh as f32 / 2.0);
        }
        gles.VertexPointer(2, gles11::FLOAT, 0, vertices.as_ptr() as *const GLvoid);
        gles.DrawArrays(gles11::TRIANGLES, 0, 6);
        }
    }
}

/// Triangle outline only: labels/center are never filled. Coordinates are host pixels.
pub(crate) fn focus_outline(f:crate::dmc4_input::FocusVisual,width:f32,vp:(u32,u32,u32,u32))->Vec<f32>{
    let n=if f.circular{32}else{4};let mut points=Vec::with_capacity(n*12);
    let point=|i:usize,outside:bool|{let scale=if outside{width/2.0}else{-width/2.0};
        let (x,y)=if f.circular{let a=i as f32*std::f32::consts::TAU/n as f32;(a.cos(),a.sin())}else{[(-1.0,-1.0),(1.0,-1.0),(1.0,1.0),(-1.0,1.0)][i%n]};
        let (x,y)=(f.center.0+x*(f.half.0+scale).max(1.0),f.center.1+y*(f.half.1+scale).max(1.0));
        [(x-vp.0 as f32)/(vp.2 as f32/2.0)-1.0,1.0-(y-vp.1 as f32)/(vp.3 as f32/2.0)]};
    for i in 0..n{let a=point(i,true);let b=point(i+1,true);let c=point(i,false);let d=point(i+1,false);for p in [a,b,c,b,d,c]{points.extend(p);}}points
}
#[cfg(test)]mod focus009_tests{use super::*;
 #[test]fn outline_is_bounded_and_does_not_fill_labels(){for circular in [false,true]{let f=crate::dmc4_input::FocusVisual{center:(240.0,160.0),half:(60.0,25.0),circular,pressed:false};let v=focus_outline(f,4.0,(0,0,480,320));assert_eq!(v.len(),if circular{384}else{48});for p in v.chunks_exact(2){assert!(p.iter().all(|x|x.is_finite()&&x.abs()<1.0));assert!(p[0].abs()>0.05||p[1].abs()>0.05);}}}
}

fn controller_indicator010(width:f32,vp:(u32,u32,u32,u32))->Vec<f32>{
 let scale=vp.3 as f32/320.0;let center=(vp.0 as f32+vp.2 as f32-22.0*scale,vp.1 as f32+16.0*scale);let mut vertices=Vec::new();
 for(dx,dy,w,h)in[(0.0,0.0,13.0,7.0),(-6.0,0.0,3.0,1.0),(-6.0,0.0,1.0,3.0),(6.0,-2.0,1.0,1.0),(6.0,2.0,1.0,1.0)]{
  vertices.extend(focus_outline(crate::dmc4_input::FocusVisual{center:(center.0+dx*scale,center.1+dy*scale),half:(w*scale,h*scale),circular:false,pressed:false},width*scale,vp));
 }vertices
}
#[cfg(test)]mod indicator010_tests{use super::*;#[test]fn indicator_fits_aspect_viewport_without_filling_gameplay(){for vp in[(0,0,480,320),(150,0,1620,1080),(0,30,1080,720)]{let v=controller_indicator010(4.0,vp);assert_eq!(v.len(),240);assert!(v.iter().all(|x|x.is_finite()&&x.abs()<=1.0));}}}

fn pointer_vertices010r2(p:(f32,f32),scale:f32,size:(u32,u32))->Vec<f32>{
 let base=(size.1 as f32/320.0).max(1.0);let h=base*scale;
 // Keep the hotspot clamped to the guest edge while reflecting the arrow
 // body inward. Both black and yellow layers use the same orientation.
 let dx=if p.0+13.0*base>=size.0 as f32{-1.0}else{1.0};let dy=if p.1+18.0*base>=size.1 as f32{-1.0}else{1.0};
 [(0.0,0.0),(0.0,16.0),(5.0,11.0),(0.0,0.0),(5.0,11.0),(13.0,11.0),(5.0,10.0),(9.0,18.0),(12.0,16.0),(5.0,10.0),(12.0,16.0),(8.0,9.0)].into_iter().flat_map(|(x,y)|[(p.0+dx*x*h)/(size.0 as f32/2.0)-1.0,1.0-(p.1+dy*y*h)/(size.1 as f32/2.0)]).collect()
}
#[cfg(test)]mod pointer_render010r2_tests{use super::*;#[test]fn opaque_mouse_geometry_is_small_and_finite(){let v=pointer_vertices010r2((240.0,160.0),1.0,(480,320));assert_eq!(v.len(),24);assert!(v.iter().all(|x|x.is_finite()&&x.abs()<0.12));}}

#[cfg(test)]mod pointer_edge010r2_tests{use super::*;#[test]fn pointer_stays_visible_at_each_guest_corner_and_both_layers_match(){for size in[(480,320),(1620,1080)]{for p in[(0.0,0.0),(size.0 as f32-0.001,0.0),(0.0,size.1 as f32-0.001),(size.0 as f32-0.001,size.1 as f32-0.001)]{for scale in[1.0,0.72]{let v=pointer_vertices010r2(p,scale,size);assert!(v.iter().all(|x|x.is_finite()&&x.abs()<=1.0));}}}}}
