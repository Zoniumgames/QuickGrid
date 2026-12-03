-- QuickGrid v0.8.0 Universal Edition | Zonium
-- Native REAPER ReaScript; no external dependencies.
local R = reaper
local section = 'Zonium_QuickGrid_Universal'
local title = 'QuickGrid'
local _, _, sec, cmd = R.get_action_context()
local function get(k, default)
  local v = R.GetExtState(section,k)
  return v == '' and default or v
end
local function put(k,v) R.SetExtState(section,k,tostring(v),true) end
local labels = {'1/128','1/64','1/32','1/16','1/8','1/4','1/2','1','2','4','T'}
local values = {1/128,1/64,1/32,1/16,1/8,1/4,1/2,1,2,4}
local auto = get('auto','1') == '1'
local scale = tonumber(get('scale','1')) or 1
local fit = get('fit','0') == '1'
local spacing = tonumber(get('spacing','2')) or 2
local radius = tonumber(get('radius','0')) or 0
local startup = get('startup','1') == '1'
local custom = {bg=get('bg','292929'),button=get('button','414141'),active=get('active','7756B5'),text=get('text','EEEEEE')}
local function save()
  put('auto',auto and 1 or 0); put('scale',scale)
  put('fit',fit and 1 or 0); put('spacing',spacing); put('radius',radius)
  for k,v in pairs(custom) do put(k,v) end
end
local heartbeat=tonumber(R.GetExtState(section,'editor_running'))
if heartbeat and R.time_precise()-heartbeat>=0 and R.time_precise()-heartbeat<2 then return end
local function beat() R.SetExtState(section,'editor_running',tostring(R.time_precise()),false) end
beat()
local EW,EH=480,410
local editor_title='QuickGrid - Appearance Settings'
gfx.init(editor_title,EW,EH,0)
local resize_since=nil
-- gfx has no native fixed-size flag. Restore the requested client size
-- after resizing settles, retaining the window position.
local function enforce_size()
  if gfx.w==EW and gfx.h==EH then resize_since=nil; return false end
  local now=R.time_precise()
  if not resize_since then resize_since=now end
  if now-resize_since<.25 or gfx.mouse_cap&1~=0 then return false end
  local _,x,y=gfx.dock(-1,0,0,0,0)
  gfx.quit()
  gfx.init(editor_title,EW,EH,0,x,y)
  resize_since=nil
  return true
end
R.atexit(function() save(); R.DeleteExtState(section,'editor_running',false); gfx.quit() end)
local function hex(s)
  local n=tonumber(s,16) or 0
  return {math.floor(n/65536)%256/255,math.floor(n/256)%256/255,n%256/255}
end
local function color(key,k)
  if auto then
    local n=R.GetThemeColor(key,0)
    if n and n>=0 then local r,g,b=R.ColorFromNative(n); return {r/255,g/255,b/255} end
  end
  return hex(custom[k])
end
local function lum(c)
  local function f(x) return x<=0.04045 and x/12.92 or ((x+0.055)/1.055)^2.4 end
  return .2126*f(c[1])+.7152*f(c[2])+.0722*f(c[3])
end
local function contrast(a,b) local x,y=lum(a),lum(b); return (math.max(x,y)+.05)/(math.min(x,y)+.05) end
local function readable(bg,fg)
  if contrast(bg,fg)>=4.5 then return fg end
  return lum(bg)>.179 and {0,0,0} or {1,1,1}
end
local function set(c) gfx.set(c[1],c[2],c[3],1) end
local keys = {bg='col_main_bg2',button='col_buttonbg',active='col_toolbar_text_on',text='col_toolbar_text'}
local function tohex(c)
  return string.format('%02X%02X%02X',math.floor(c[1]*255+.5),math.floor(c[2]*255+.5),math.floor(c[3]*255+.5))
end
local function pick(k)
  local c=color(keys[k],k)
  local initial=R.ColorToNative(math.floor(c[1]*255+.5),math.floor(c[2]*255+.5),math.floor(c[3]*255+.5))
  local ok,n=R.GR_SelectColor(0,initial)
  if ok and ok~=0 and n then
    if auto then for key,theme in pairs(keys) do custom[key]=tohex(color(theme,key)) end end
    local r,g,b=R.ColorFromNative(n)
    custom[k]=string.format('%02X%02X%02X',r,g,b); auto=false; save()
  end
end
local function reset()
  auto=true; scale=1; spacing=2; radius=0; fit=false
  custom={bg='292929',button='414141',active='7756B5',text='EEEEEE'}
  save()
end
local function rounded(x,y,w,h,r)
  -- Rasterize a single rounded rectangle, without overlapping circles.
  local l,t=math.ceil(x),math.ceil(y)
  local right,bottom=math.floor(x+w),math.floor(y+h)
  w,h=right-l,bottom-t
  if w<=0 or h<=0 then return end
  r=math.max(0,math.min(r,w/2,h/2))
  if r<1 then gfx.rect(l,t,w,h,1); return end
  for row=0,h-1 do
    local dy=math.max(0,r-(row+.5),(row+.5)-(h-r))
    local inset=math.max(0,math.ceil(r-math.sqrt(math.max(0,r*r-dy*dy))-.5))
    if w>2*inset then gfx.rect(l+inset,t+row,w-2*inset,1,1) end
  end
end
-- Independent editor; settings are shared with the docked script.
local drag=nil
local function editor(click,down)
  local W,H=EW,EH
  local function theme(key,fallback)
    local n=R.GetThemeColor(key,0)
    if n and n>=0 then local r,g,b=R.ColorFromNative(n); return {r/255,g/255,b/255} end
    return fallback
  end
  local function mix(a,b,f) return {a[1]*(1-f)+b[1]*f,a[2]*(1-f)+b[2]*f,a[3]*(1-f)+b[3]*f} end
  local base=theme('col_main_bg2',{.20,.20,.20})
  local panel=theme('col_buttonbg',{.28,.28,.28})
  local ink=readable(base,theme('col_main_text',{.88,.89,.91}))
  local accent=theme('col_toolbar_text_on',{.24,.65,.85})
  local shadow=theme('col_main_3dsh',mix(base,{0,0,0},.4))
  local highlight=theme('col_main_3dhl',mix(panel,{1,1,1},.25))
  local function text(x,y,str,size,c)
    set(c or ink); gfx.setfont(1,'Arial',size or 14); gfx.x=x; gfx.y=y; gfx.drawstr(str)
  end
  local function hit(x,y,w,h) return gfx.mouse_x>=x and gfx.mouse_x<x+w and gfx.mouse_y>=y and gfx.mouse_y<y+h end
  local function button(x,y,w,h,label,on)
    local face=on and accent or panel
    set(shadow); gfx.rect(x,y,w,h,1)
    set(face); gfx.rect(x+1,y+1,w-2,h-2,1)
    set(readable(face,ink)); gfx.setfont(1,'Arial',14); gfx.x=x; gfx.y=y; gfx.drawstr(label,5,x+w,y+h)
    return click and hit(x,y,w,h)
  end
  local function slider(id,y,label,value,lo,hi,step,display)
    local x=180; local w=math.max(80,W-x-66)
    text(18,y-5,label); text(x+w+12,y-5,display)
    if click and hit(x-7,y-10,w+14,28) then drag=id end
    if down and drag==id then
      local f=math.max(0,math.min(1,(gfx.mouse_x-x)/w))
      value=math.max(lo,math.min(hi,lo+math.floor(f*(hi-lo)/step+.5)*step))
    end
    set(shadow); gfx.rect(x,y+3,w,6,1)
    set(highlight); gfx.line(x,y+9,x+w,y+9)
    local pos=(value-lo)/(hi-lo)*w
    set(accent); if pos>0 then gfx.rect(x,y+4,pos,3,1) end
    local thumb=math.floor(x+pos)-5
    set(shadow); gfx.rect(thumb,y-4,11,20,1)
    set(panel); gfx.rect(thumb+1,y-3,9,18,1)
    set(highlight); gfx.line(thumb+1,y-3,thumb+9,y-3)
    set(ink); gfx.line(thumb+5,y+1,thumb+5,y+10)
    return value
  end
  if not down then drag=nil end
  set(base); gfx.rect(0,0,gfx.w,gfx.h,1)
  text(18,12,'Appearance Settings',20)
  text(18,43,'Preview')
  local bg=color(keys.bg,'bg'); local btn=color(keys.button,'button'); local ac=color(keys.active,'active'); local fg=color(keys.text,'text')
  if contrast(ac,btn)<1.5 then ac=readable(btn,ac) end
  set(bg); rounded(18,64,W-36,36,3)
  local bw=(W-36)/11
  if fit then bw=math.min(bw,math.max(32*scale,spacing+34*scale)) end
  for i,label in ipairs(labels) do
    local c=i==6 and ac or btn; local gap=math.min(spacing,bw/2,18)
    local x=18+(i-1)*bw
    set(c); rounded(x+gap/2,64+gap/2,bw-gap,36-gap,radius)
    set(readable(c,fg)); gfx.setfont(1,'Arial',math.max(8,math.floor(math.min(14*scale,32,bw/(#label*.62)))))
    gfx.x=x; gfx.y=64; gfx.drawstr(label,5,x+bw,100)
  end
  text(18,119,'Layout')
  if button(180,110,100,28,'Fit',fit) then fit=true end
  if button(288,110,100,28,'Stretch',not fit) then fit=false end
  scale=slider('font',157,'Font size',scale,.6,2,.05,tostring(math.floor(14*scale+.5))..' px')
  spacing=slider('spacing',190,'Button spacing',spacing,0,12,1,tostring(spacing)..' px')
  radius=slider('radius',223,'Corner rounding',radius,0,12,1,tostring(radius)..' px')
  text(18,255,'Colors')
  if button(180,246,100,28,'Theme',auto) then auto=true end
  if button(288,246,100,28,'Custom',not auto) then
    if auto then for k,key in pairs(keys) do custom[k]=tohex(color(key,k)) end; auto=false end
  end
  local sw=math.max(70,(W-48)/4)
  for i,k in ipairs({'bg','button','active','text'}) do
    local x=18+(i-1)*(sw+4); local c=color(keys[k],k)
    text(x,287,({'Background','Inactive','Active','Text'})[i],12)
    set(c); rounded(x,306,sw-4,29,4)
    set(readable(c,{.9,.9,.9})); gfx.setfont(1,'Arial',12); gfx.x=x; gfx.y=306; gfx.drawstr('#'..tohex(c),5,x+sw-4,335)
    if click and hit(x,306,sw-4,29) then pick(k) end
  end
  if button(18,360,145,32,'Reset defaults',false) then reset() end
  if button(W-118,360,100,32,'Done',true) then return false end
end

local previous=0
local function loop()
  if gfx.getchar()<0 then return end
  beat()
  if enforce_size() then previous=0; drag=nil; R.defer(loop); return end
  local cap=gfx.mouse_cap
  local click=cap&1~=0 and previous&1==0
  previous=cap
  local before=table.concat({tostring(auto),scale,tostring(fit),spacing,radius,custom.bg,custom.button,custom.active,custom.text},'|')
  if editor(click,cap&1~=0)==false then return end
  local after=table.concat({tostring(auto),scale,tostring(fit),spacing,radius,custom.bg,custom.button,custom.active,custom.text},'|')
  if before~=after then save() end
  gfx.update(); R.defer(loop)
end
loop()
