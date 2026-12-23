param([int]$TargetPid=45380,[int]$TargetTid=52868)
$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Threading;
public static class CliboStackSample {
 [DllImport("kernel32.dll",SetLastError=true)] static extern IntPtr OpenProcess(uint access,bool inherit,int pid);
 [DllImport("kernel32.dll",SetLastError=true)] static extern IntPtr OpenThread(uint access,bool inherit,int tid);
 [DllImport("kernel32.dll")] static extern uint SuspendThread(IntPtr thread);
 [DllImport("kernel32.dll")] static extern uint ResumeThread(IntPtr thread);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool GetThreadContext(IntPtr thread,IntPtr context);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
 [DllImport("dbghelp.dll",CharSet=CharSet.Ansi,SetLastError=true)] static extern bool SymInitialize(IntPtr process,string path,bool invade);
 [DllImport("dbghelp.dll")] static extern uint SymSetOptions(uint options);
 [DllImport("dbghelp.dll")] static extern bool SymCleanup(IntPtr process);
 [DllImport("dbghelp.dll",SetLastError=true)] static extern bool SymFromAddr(IntPtr process,ulong address,out ulong displacement,IntPtr symbol);
 [DllImport("dbghelp.dll")] static extern IntPtr SymFunctionTableAccess64(IntPtr process,ulong address);
 [DllImport("dbghelp.dll")] static extern ulong SymGetModuleBase64(IntPtr process,ulong address);
 delegate IntPtr TableCallback(IntPtr process,ulong address);
 delegate ulong BaseCallback(IntPtr process,ulong address);
 [DllImport("dbghelp.dll",SetLastError=true)] static extern bool StackWalk64(uint machine,IntPtr process,IntPtr thread,IntPtr frame,IntPtr context,IntPtr read,TableCallback table,BaseCallback module,IntPtr translate);
 static void Clear(IntPtr p,int length) { Marshal.Copy(new byte[length],0,p,length); }
 static string Resolve(IntPtr process,ulong address) {
  IntPtr symbol=Marshal.AllocHGlobal(2200);
  try { Clear(symbol,2200); Marshal.WriteInt32(symbol,88); Marshal.WriteInt32(symbol,80,2048); ulong d;
   if(SymFromAddr(process,address,out d,symbol)) return Marshal.PtrToStringAnsi(IntPtr.Add(symbol,84))+"+0x"+d.ToString("x");
   return "0x"+address.ToString("x");
  } finally {Marshal.FreeHGlobal(symbol);}
 }
 public static string Run(int pid,int tid,string path) {
  IntPtr p=OpenProcess(0x410,false,pid), t=OpenThread(0x4a,false,tid);
  if(p==IntPtr.Zero||t==IntPtr.Zero) throw new Exception("Open failed: "+Marshal.GetLastWin32Error());
  var output=new List<string>(); var samples=new List<List<ulong>>();
  IntPtr raw=Marshal.AllocHGlobal(1248), frame=Marshal.AllocHGlobal(512);
  IntPtr ctx=new IntPtr((raw.ToInt64()+15)&~15L);
  TableCallback table=SymFunctionTableAccess64; BaseCallback module=SymGetModuleBase64;
  try {
   SymSetOptions(0x80000016); // local symbols only; no symbol-server network access
   if(!SymInitialize(p,path,true)) throw new Exception("SymInitialize failed: "+Marshal.GetLastWin32Error());
   for(int i=0;i<12;i++) {
    Clear(ctx,1232); Clear(frame,512); Marshal.WriteInt32(ctx,48,0x10000b);
    var frames=new List<ulong>(); var watch=System.Diagnostics.Stopwatch.StartNew();
    if(SuspendThread(t)==uint.MaxValue) throw new Exception("Suspend failed");
    try {
     if(!GetThreadContext(t,ctx)) throw new Exception("Context failed: "+Marshal.GetLastWin32Error());
     ulong rip=(ulong)Marshal.ReadInt64(ctx,248),rsp=(ulong)Marshal.ReadInt64(ctx,152),rbp=(ulong)Marshal.ReadInt64(ctx,160);
     frames.Add(rip);
     Marshal.WriteInt64(frame,0,(long)rip); Marshal.WriteInt32(frame,12,3);
     Marshal.WriteInt64(frame,32,(long)rbp); Marshal.WriteInt32(frame,44,3);
     Marshal.WriteInt64(frame,48,(long)rsp); Marshal.WriteInt32(frame,60,3);
     for(int j=0;j<28 && watch.ElapsedMilliseconds<150;j++) {
      if(!StackWalk64(0x8664,p,t,frame,ctx,IntPtr.Zero,table,module,IntPtr.Zero)) break;
      ulong pc=(ulong)Marshal.ReadInt64(frame); if(pc==0) break; if(frames[frames.Count-1]!=pc)frames.Add(pc);
     }
    } finally { ResumeThread(t); }
    samples.Add(frames); Thread.Sleep(137);
   }
   for(int i=0;i<samples.Count;i++) {output.Add("SAMPLE "+i); foreach(ulong a in samples[i])output.Add("  "+Resolve(p,a));}
   return string.Join(Environment.NewLine,output);
  } finally {SymCleanup(p); CloseHandle(t); CloseHandle(p); Marshal.FreeHGlobal(raw); Marshal.FreeHGlobal(frame);}
 }
}
'@
[CliboStackSample]::Run($TargetPid,$TargetTid,'E:\Hero\code-train\clibo\native\target\release')
