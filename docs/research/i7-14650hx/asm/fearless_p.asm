140004e90  push rsi
140004e91  push rdi
140004e92  sub rsp, 0x28
140004e96  mov eax, edx
140004e98  movsxd rdx, edx
140004e9b  lea r8, [rdx + 0x1]
140004e9f  cmp edx, -0x1
140004ea2  je 0x140004ff3 <.text+0x3ff3>
140004ea8  cmp eax, 0x20
140004eab  jae 0x140004eb9 <.text+0x3eb9>
140004ead  xor eax, eax
140004eaf  add rsp, 0x28
140004eb3  pop rdi
140004eb4  pop rsi
140004eb5  vzeroupper
140004eb8  ret
140004eb9  add rdx, -0x20
140004ebd  mov r9, rdx
140004ec0  shr r9, 0x5
140004ec4  je 0x140004f81 <.text+0x3f81>
140004eca  inc r9
140004ecd  and r9, -0x2
140004ed1  xor edi, edi
140004ed3  vpbroadcastd ymm0, dword ptr [rip + 0x1f5e4] # 0x1400244c0
140004edc  vpbroadcastd ymm1, dword ptr [rip + 0x1f5df] # 0x1400244c4
140004ee5  vpbroadcastd ymm2, dword ptr [rip + 0x1f5da] # 0x1400244c8
140004eee  xor eax, eax
140004ef0  xor esi, esi
140004ef2  nop word ptr cs:[rax + rax]
140004f00  lea r11, [rdi + 0x21]
140004f04  cmp r11, r8
140004f07  ja 0x140004fd9 <.text+0x3fd9>
140004f0d  lea r10, [rdi + 0x20]
140004f11  lea r11, [rdi + 0x41]
140004f15  cmp r10, -0x22
140004f19  ja 0x140004fdc <.text+0x3fdc>
140004f1f  cmp r11, r8
140004f22  ja 0x140004fdc <.text+0x3fdc>
140004f28  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi]
140004f2d  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x1]
140004f33  vpcmpeqb ymm4, ymm4, ymm2
140004f37  vpand ymm3, ymm3, ymm4
140004f3b  vpmovmskb r10d, ymm3
140004f3f  popcnt r10d, r10d
140004f44  mov r11, rax
140004f47  add r11, r10
140004f4a  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi + 0x20]
140004f50  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x21]
140004f56  add rsi, 0x2
140004f5a  vpcmpeqb ymm4, ymm4, ymm2
140004f5e  vpand ymm3, ymm3, ymm4
140004f62  vpmovmskb eax, ymm3
140004f66  popcnt eax, eax
140004f6a  add rax, r11
140004f6d  add rdi, 0x40
140004f71  cmp r9, rsi
140004f74  jne 0x140004f00 <.text+0x3f00>
140004f76  test dl, 0x20
140004f79  jne 0x140004eaf <.text+0x3eaf>
140004f7f  jmp 0x140004f85 <.text+0x3f85>
140004f81  xor eax, eax
140004f83  xor esi, esi
140004f85  mov r10, rsi
140004f88  shl r10, 0x5
140004f8c  lea r11, [r10 + 0x21]
140004f90  cmp r10, -0x22
140004f94  ja 0x140004fdc <.text+0x3fdc>
140004f96  cmp r11, r8
140004f99  ja 0x140004fdc <.text+0x3fdc>
140004f9b  vmovdqu ymm0, ymmword ptr [rcx + r10]
140004fa1  vmovdqu ymm1, ymmword ptr [rcx + r10 + 0x1]
140004fa8  vpcmpeqb ymm0, ymm0, ymmword ptr [rip + 0x1f4b0] # 0x140024460
140004fb0  vpand ymm1, ymm1, ymmword ptr [rip + 0x1f4c8] # 0x140024480
140004fb8  vpcmpeqb ymm1, ymm1, ymmword ptr [rip + 0x1f4e0] # 0x1400244a0
140004fc0  vpand ymm0, ymm0, ymm1
140004fc4  vpmovmskb ecx, ymm0
140004fc8  popcnt ecx, ecx
140004fcc  add rax, rcx
140004fcf  add rsp, 0x28
140004fd3  pop rdi
140004fd4  pop rsi
140004fd5  vzeroupper
140004fd8  ret
140004fd9  mov r10, rdi
140004fdc  lea r9, [rip + 0x1f54d] # 0x140024530
140004fe3  mov rcx, r10
140004fe6  mov rdx, r11
140004fe9  vzeroupper
140004fec  call 0x140023780 <.text+0x22780>
140004ff1  ud2
140004ff3  lea r9, [rip + 0x1f54e] # 0x140024548
140004ffa  xor ecx, ecx
140004ffc  call 0x140023780 <.text+0x22780>
140005001  ud2
