#![allow(non_snake_case)]
use std::ffi::{c_void,c_char};
type H = isize;
type Reg = unsafe extern "C" fn(*const c_char,*mut c_void)->i32;
type Get = unsafe extern "C" fn(*const c_char)->*mut c_void;
type Grid = unsafe extern "C" fn(*mut c_void,bool,*mut f64,*mut i32,*mut f64)->i32;
#[repr(C)] pub struct Info { version:i32, main:H, register:Reg, get:Get }
#[repr(C)] #[derive(Default,PartialEq,Copy,Clone)] struct Rect { l:i32,t:i32,r:i32,b:i32 }
#[repr(C)] struct Paint { dc:H,erase:i32,rect:Rect,restore:i32,inc:i32,res:[u8;32] }
#[repr(C)] struct Class { style:u32,proc:unsafe extern "system" fn(H,u32,usize,isize)->isize,ce:i32,we:i32,instance:H,icon:H,cursor:H,brush:H,menu:*const u8,name:*const u8 }
#[link(name="user32")] extern "system" {
fn RegisterClassA(c:*const Class)->u16; fn UnregisterClassA(n:*const u8,h:H)->i32;
fn CreateWindowExA(ex:u32,c:*const u8,n:*const u8,s:u32,x:i32,y:i32,w:i32,h:i32,p:H,m:H,i:H,v:*mut c_void)->H;
fn DestroyWindow(h:H)->i32; fn IsWindow(h:H)->i32; fn IsWindowVisible(h:H)->i32;
fn EnumChildWindows(h:H,f:unsafe extern "system" fn(H,isize)->i32,p:isize)->i32;
fn GetClassNameA(h:H,b:*mut u8,n:i32)->i32; fn GetWindowTextA(h:H,b:*mut u8,n:i32)->i32;
fn GetClientRect(h:H,r:*mut Rect)->i32; fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,ht:i32,flags:u32)->i32;
fn DefWindowProcA(h:H,m:u32,w:usize,l:isize)->isize; fn BeginPaint(h:H,p:*mut Paint)->H; fn EndPaint(h:H,p:*const Paint)->i32;
fn FillRect(dc:H,r:*const Rect,b:H)->i32; fn DrawTextA(dc:H,t:*const u8,n:i32,r:*mut Rect,f:u32)->i32;
fn InvalidateRect(h:H,r:*const Rect,e:i32)->i32; fn GetDpiForWindow(h:H)->u32;
fn LoadCursorA(h:H,n:usize)->H;
}
#[link(name="gdi32")] extern "system" {fn CreateSolidBrush(c:u32)->H;fn DeleteObject(h:H)->i32;fn SetBkMode(h:H,m:i32)->i32;fn SetTextColor(h:H,c:u32)->u32;fn GetStockObject(i:i32)->H;fn SelectObject(dc:H,o:H)->H;}
static mut MAIN:H=0; static mut INSTANCE:H=0; static mut BAR:H=0; static mut PARENT:H=0; static mut FOUND:H=0; static mut REGISTER:Option<Reg>=None; static mut GRID:Option<Grid>=None; static mut UPDATE:Option<unsafe extern "C" fn()>=None; static mut ACTIVE:i32=-1; static mut TRIP:bool=false; static mut LAST:Rect=Rect{l:0,t:0,r:0,b:0};
const NAME:&[u8]=b"ZoniumQuickGrid01\0";
const VALUES:[f64;10]=[1./128.,1./64.,1./32.,1./16.,1./8.,1./4.,1./2.,1.,2.,4.];
const LABELS:[&[u8];11]=[b"1/128",b"1/64",b"1/32",b"1/16",b"1/8",b"1/4",b"1/2",b"1",b"2",b"4",b"T"];
unsafe fn read()->f64 {let mut d=0.; if let Some(g)=GRID {g(std::ptr::null_mut(),false,&mut d,std::ptr::null_mut(),std::ptr::null_mut());} d}
unsafe fn sync(){let d=read();let mut a=-1;let mut t=false;for (i,v) in VALUES.iter().enumerate(){if (d-*v).abs()<1e-7 {a=i as i32;break;} if (d-*v*2./3.).abs()<1e-7 {a=i as i32;t=true;break;}} if a!=ACTIVE||t!=TRIP {ACTIVE=a;TRIP=t;if BAR!=0{InvalidateRect(BAR,std::ptr::null(),0);}}}
unsafe fn choose(i:usize){let mut d=read();if i==10 {if ACTIVE<0{return;} d=VALUES[ACTIVE as usize]*if TRIP{1.}else{2./3.};} else if i<10 {d=VALUES[i]*if TRIP{2./3.}else{1.};} else{return;} if let Some(g)=GRID {g(std::ptr::null_mut(),true,&mut d,std::ptr::null_mut(),std::ptr::null_mut());} if let Some(f)=UPDATE{f();}sync();}
unsafe fn fill(dc:H,r:&Rect,c:u32){let b=CreateSolidBrush(c);FillRect(dc,r,b);DeleteObject(b);}
unsafe extern "system" fn proc(h:H,m:u32,w:usize,l:isize)->isize {match m {0x14=>1,0x21=>3,0x201=>{let mut r=Rect::default();GetClientRect(h,&mut r);let x=(l as u16) as i32;if x>=0&&x<r.r&&r.r>0{choose((x*11/r.r) as usize);}0},0xF=>{let mut p:Paint=std::mem::zeroed();let dc=BeginPaint(h,&mut p);let mut r=Rect::default();GetClientRect(h,&mut r);fill(dc,&r,0x292929);SetBkMode(dc,1);SetTextColor(dc,0xEEEEEE);let old=SelectObject(dc,GetStockObject(17));for i in 0..11{let mut b=Rect{l:i*r.r/11+1,t:1,r:(i+1)*r.r/11-1,b:r.b-1};fill(dc,&b,if ACTIVE==i||i==10&&TRIP{0xB55677}else{0x414141});let label=LABELS[i as usize];DrawTextA(dc,label.as_ptr(),label.len() as i32,&mut b,0x25);}SelectObject(dc,old);EndPaint(h,&p);0},_=>DefWindowProcA(h,m,w,l)}}
unsafe extern "system" fn find(h:H,_:isize)->i32 {let mut c=[0u8;128];let mut t=[0u8;128];let n=GetClassNameA(h,c.as_mut_ptr(),128).max(0) as usize;let k=GetWindowTextA(h,t.as_mut_ptr(),128).max(0) as usize;let class=String::from_utf8_lossy(&c[..n]).to_ascii_lowercase();let title=String::from_utf8_lossy(&t[..k]).to_ascii_lowercase();if IsWindowVisible(h)!=0&&(class.contains("transport")||title=="transport"){let mut r=Rect::default();GetClientRect(h,&mut r);if r.r>600&&r.b>=20&&r.b<150{FOUND=h;return 0;}}1}
unsafe extern "C" fn tick(){if BAR!=0&&IsWindow(BAR)==0{BAR=0;PARENT=0;}FOUND=0;EnumChildWindows(MAIN,find,0);if FOUND==0{if BAR!=0{DestroyWindow(BAR);BAR=0;}PARENT=0;return;}if PARENT!=FOUND||BAR==0{if BAR!=0{DestroyWindow(BAR);}PARENT=FOUND;BAR=CreateWindowExA(4,NAME.as_ptr(),b"QuickGrid\0".as_ptr(),0x50000000,0,0,1,1,PARENT,0,INSTANCE,std::ptr::null_mut());LAST=Rect::default();}if BAR==0{return;}let mut r=Rect::default();GetClientRect(PARENT,&mut r);let scale=GetDpiForWindow(PARENT).max(96) as i32;let width=285*scale/96;let height=21*scale/96;let right=252*scale/96;let x=r.r-right-width;let y=(r.b-height)/2;if x<r.r/2||y<0{SetWindowPos(BAR,0,0,0,0,0,0x97);return;}let pos=Rect{l:x,t:y,r:width,b:height};if pos!=LAST{SetWindowPos(BAR,0,x,y,width,height,0x50);LAST=pos;}else{SetWindowPos(BAR,0,0,0,0,0,0x53);}sync();}
#[no_mangle] pub unsafe extern "C" fn ReaperPluginEntry(instance:H,info:*mut Info)->i32 {if info.is_null(){if let Some(r)=REGISTER{r(b"-timer\0".as_ptr() as _,tick as *mut c_void);}if BAR!=0&&IsWindow(BAR)!=0{DestroyWindow(BAR);}UnregisterClassA(NAME.as_ptr(),INSTANCE);return 0;}let i=&*info;if i.version!=0x20e{return 0;}let g=(i.get)(b"GetSetProjectGrid\0".as_ptr() as _);if g.is_null(){return 0;}GRID=Some(std::mem::transmute(g));let u=(i.get)(b"UpdateArrange\0".as_ptr() as _);if !u.is_null(){UPDATE=Some(std::mem::transmute(u));}MAIN=i.main;INSTANCE=instance;REGISTER=Some(i.register);let c=Class{style:0,proc,ce:0,we:0,instance,icon:0,cursor:LoadCursorA(0,32512),brush:0,menu:std::ptr::null(),name:NAME.as_ptr()};if RegisterClassA(&c)==0{return 0;}if (i.register)(b"timer\0".as_ptr() as _,tick as *mut c_void)==0{UnregisterClassA(NAME.as_ptr(),instance);return 0;}1}
