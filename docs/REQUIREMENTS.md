# Requirements

**Status:** Initial baseline\
**Date:** 2026-12-07

This document records project-level requirements. Implementation status
is tracked separately in `MILESTONE_LOG.md` and `KNOWN_ISSUES.md`.

## 1. Architecture requirements

```txt
  -----------------------------------------------------------------------
  ID                      Requirement             Priority
  ----------------------- ----------------------- -----------------------
  REQ-ARCH-001            The project must use a  Must
                          custom engine, not an   
                          existing game engine.   

  REQ-ARCH-002            Rust owns the primary   Must
                          engine runtime and      
                          gameplay systems.       

  REQ-ARCH-003            C owns the initial      Must
                          native Win32 platform   
                          backend behind a narrow 
                          C ABI.                  

  REQ-ARCH-004            C++ is restricted to    Must
                          standalone development  
                          tools unless a new ADR  
                          approves otherwise.     

  REQ-ARCH-005            Engine code, game code, Must
                          tools, native code, and 
                          assets must have clear  
                          boundaries.             
  -----------------------------------------------------------------------
```

## 2. Platform requirements

```txt
  -----------------------------------------------------------------------
  ID                      Requirement             Priority
  ----------------------- ----------------------- -----------------------
  REQ-PLAT-001            First development       Must
                          target is Windows x64.  

  REQ-PLAT-002            Initial windowing and   Must
                          event handling use      
                          Win32 APIs directly     
                          from C.                 

  REQ-PLAT-003            Window/message-pump     Must
                          ownership and thread    
                          rules must be           
                          documented.             

  REQ-PLAT-004            Platform APIs exposed   Must
                          to Rust use             
                          fixed-layout C ABI      
                          types and explicit      
                          ownership.              

  REQ-PLAT-005            Linux may be added      Should
                          later through a         
                          separate platform       
                          backend.                
  -----------------------------------------------------------------------
```

## 3. Graphics requirements

```txt
  -----------------------------------------------------------------------
  ID                      Requirement             Priority
  ----------------------- ----------------------- -----------------------
  REQ-GFX-001             Use Vulkan directly     Must
                          through `ash`; do not   
                          use `wgpu`.             

  REQ-GFX-002             Vulkan 1.1 is the       Must
                          proposed initial        
                          runtime baseline;       
                          validate through a      
                          prototype.              

  REQ-GFX-003             Query loader/device API Must
                          versions, extensions,   
                          features, queues, and   
                          surface capabilities.   

  REQ-GFX-004             Verify device-level     Must
                          `VK_KHR_swapchain` and  
                          actual Win32            
                          presentation support.   

  REQ-GFX-005             Compile GLSL shaders to Must
                          SPIR-V.                 

  REQ-GFX-006             Present a deterministic Must
                          clear-only frame before 
                          advancing to scene      
                          rendering.              

  REQ-GFX-007             Enable optional/newer   Must
                          Vulkan features only    
                          after querying support. 

  REQ-GFX-008             GPU resource lifetime   Must
                          and synchronization     
                          must be explicit.       
  -----------------------------------------------------------------------
```

## 4. Build and quality requirements

```txt
  -----------------------------------------------------------------------
  ID                      Requirement             Priority
  ----------------------- ----------------------- -----------------------
  REQ-BUILD-001           Cargo manages the Rust  Must
                          workspace.              

  REQ-BUILD-002           The `cc` crate compiles Must
                          native C from Cargo     
                          build scripts.          

  REQ-BUILD-003           CMake builds standalone Must
                          C++ tools.              

  REQ-QUAL-001            Changes should be small Must
                          and compilable.         

  REQ-QUAL-002            Do not claim a build or Must
                          test passed without     
                          running it.             

  REQ-QUAL-003            New dependencies        Must
                          require purpose,        
                          trade-offs,             
                          alternatives, license,  
                          and platform impact     
                          review.                 

  REQ-QUAL-004            Milestone acceptance    Must
                          criteria and test       
                          evidence must be        
                          recorded.               
  -----------------------------------------------------------------------
```

## 5. Gameplay gate

RPG gameplay work is blocked until the renderer can: 1. Create a Win32
Vulkan surface. 2. Select a compatible physical device. 3. Find graphics
and presentation queue support. 4. Create a swapchain. 5. Present a
deterministic frame.

This gate prevents game systems from being built on an unverified
rendering foundation.
