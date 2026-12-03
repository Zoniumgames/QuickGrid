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
local dock = tonumber(get('dock','0')) or 0
local lastdock = tonumber(get('lastdock','1')) or 1
local _, script_path = R.get_action_context()
local editor_path = script_path:match('^(.*[/\\])') .. 'QuickGrid_Appearance_v0.8.0.lua'
local function reload_appearance()
  auto = get('auto','1') == '1'
  scale = tonumber(get('scale','1')) or 1
  fit = get('fit','0') == '1'
  spacing = tonumber(get('spacing','2')) or 2
  radius = tonumber(get('radius','0')) or 0
  for k,v in pairs(custom) do custom[k]=get(k,v) end
end
local function open()
  gfx.init(title, tonumber(get('w','380')), tonumber(get('h','38')), dock, tonumber(get('x','100')), tonumber(get('y','100')))
end
local function save()
  local d,x,y,w,h = gfx.dock(-1,0,0,0,0)
  if d then dock=d; put('dock',d); if d>0 then lastdock=d; put('lastdock',d) end end
  if w and w>0 then put('w',w); put('h',h); put('x',x); put('y',y) end
  put('startup',startup and 1 or 0)
end
-- Register a startup hook without replacing existing user code.
local function install_startup()
  local named = R.ReverseNamedCommandLookup(cmd)
  if not named or named == '' then return false end
  if named:sub(1,1) ~= '_' then named = '_' .. named end
  put('action',named)
  local dir = R.GetResourcePath() .. '/Scripts'
  R.RecursiveCreateDirectory(dir,0)
  local path = dir .. '/__startup.lua'
  local f = io.open(path,'r')
  local old = f and f:read('*a') or ''
  if f then f:close() end
  if old:find('-- Zonium QuickGrid startup hook',1,true) then return true end
  f = io.open(path,'a')
  if not f then return false end
  local ok = f:write([=[

-- Zonium QuickGrid startup hook
reaper.defer(function()
  local section = 'Zonium_QuickGrid_Universal'
  if reaper.GetExtState(section,'startup') == '1' then
    local id = reaper.NamedCommandLookup(reaper.GetExtState(section,'action'))
    if id ~= 0 then reaper.Main_OnCommand(id,0) end
  end
end)
]=])
  f:close()
  return not not ok
end
local function finish()
  R.SetToggleCommandState(sec,cmd,0); R.RefreshToolbar2(sec,cmd)
  save()
  R.DeleteExtState(section,'running',false)
  R.DeleteExtState(section,'stop',false)
  gfx.quit()
end
-- A second invocation requests shutdown of the running instance.
-- Timestamp avoids a stale flag after an abnormal shutdown.
local heartbeat=tonumber(R.GetExtState(section,'running'))
if heartbeat and R.time_precise()-heartbeat>=0 and R.time_precise()-heartbeat<2 then
  R.SetExtState(section,'stop','1',false); return
end
open()
put('startup',startup and 1 or 0)
if startup and not install_startup() then
  R.ShowMessageBox('Could not register automatic startup. Check Scripts/__startup.lua.','QuickGrid',0)
end
R.DeleteExtState(section,'stop',false)
R.SetExtState(section,'running',tostring(R.time_precise()),false)
R.SetToggleCommandState(sec,cmd,1); R.RefreshToolbar2(sec,cmd)
R.atexit(finish)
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
local function state()
  local _,d=R.GetSetProjectGrid(0,false)
  for i,v in ipairs(values) do
    if math.abs(d-v)<1e-7 then return i,false end
    if math.abs(d-v*2/3)<1e-7 then return i,true end
  end
  return 0,false
end
local function choose(i)
  local a,t=state()
  if i==11 then if a==0 then return end; i=a; t=not t end
  R.GetSetProjectGrid(0,true,values[i]*(t and 2/3 or 1)); R.UpdateArrange()
end
local keys = {bg='col_main_bg2',button='col_buttonbg',active='col_toolbar_text_on',text='col_toolbar_text'}
local function enter_editor()
  local f=io.open(editor_path,'r')
  if not f then R.ShowMessageBox('Keep the Appearance Lua file next to QuickGrid.','QuickGrid',0); return end
  f:close()
  local id=R.AddRemoveReaScript(true,0,editor_path,true)
  if id and id>0 then R.Main_OnCommand(id,0) else R.ShowMessageBox('Could not register Appearance Editor.','QuickGrid',0) end
end
local function menu()
  gfx.x,gfx.y=gfx.mouse_x,gfx.mouse_y
  local n=gfx.showmenu(table.concat({dock>0 and 'Undock' or 'Dock','Appearance Settings...',
    (startup and '!' or '')..'Launch on REAPER startup','Close QuickGrid'},'|'))
  if n==1 then
    if dock>0 then lastdock=dock; dock=0 else dock=lastdock end
    gfx.dock(dock)
  elseif n==2 then enter_editor()
  elseif n==3 then
    startup=not startup
    if startup and not install_startup() then startup=false; R.ShowMessageBox('Startup hook could not be installed.','QuickGrid',0) end
  elseif n==4 then save(); return false end
  save(); return true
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
local previous=0
local lastsave=0
local function loop()
  if R.GetExtState(section,'stop')=='1' then return end
  local ch=gfx.getchar()
  if ch<0 then return end
  reload_appearance()
  local now=R.time_precise()
  R.SetExtState(section,'running',tostring(now),false)
  if now-lastsave>1 then save(); lastsave=now end
  local bg=color('col_main_bg2','bg')
  local btn=color('col_buttonbg','button')
  local active=color('col_toolbar_text_on','active')
  local fg=color('col_toolbar_text','text')
  if contrast(active,btn)<1.5 then active=readable(btn,active) end
  local a,t=state()
  set(bg); gfx.rect(0,0,gfx.w,gfx.h,1)
  local cap=gfx.mouse_cap
  local click=cap&1~=0 and previous&1==0
  local right=cap&2~=0 and previous&2==0
  previous=cap
  if right then
    if not menu() then save(); return end
  end
  local w,h=gfx.w,gfx.h
  local cols=math.max(1,math.min(11,math.floor(w/(33*scale))))
  local rows=math.ceil(11/cols)
  local compact=h/rows<18*scale or w<45
  local function draw(i,label,x,y,bw,bh,selected)
    local c=selected and active or btn
    local gap=math.min(spacing,bw/2,bh/2)
    set(c); rounded(x+gap/2,y+gap/2,bw-gap,bh-gap,radius)
    set(readable(c,fg))
    gfx.setfont(1,'Arial',math.max(8,math.floor(math.min(14*scale,bh-4,bw/(#label*.62)))))
    gfx.x=x; gfx.y=y; gfx.drawstr(label,5,x+bw,y+bh)
    return click and gfx.mouse_x>=x and gfx.mouse_x<x+bw and gfx.mouse_y>=y and gfx.mouse_y<y+bh
  end
  if compact then
    if draw(0,(labels[a] or 'Grid')..' v',0,0,w*2/3,h,false) then
      gfx.x,gfx.y=gfx.mouse_x,gfx.mouse_y
      local items={}; for i=1,10 do items[i]=(i==a and '!' or '')..labels[i] end
      local n=gfx.showmenu(table.concat(items,'|')); if n>0 then choose(n) end
    end
    if draw(11,'T',w*2/3,0,w/3,h,t) then choose(11) end
  else
    for i,label in ipairs(labels) do
      local col=(i-1)%cols; local row=math.floor((i-1)/cols)
      local bw=fit and math.min(w/cols,math.max(32*scale,spacing+34*scale)) or w/cols
      if draw(i,label,col*bw,row*h/rows,bw,h/rows,i==a or (i==11 and t)) then choose(i) end
    end
  end
  gfx.update(); R.defer(loop)
end
loop()
