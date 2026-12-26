140005e00  test edx, edx
140005e02  jle 0x140005e26 <.text+0x4e26>
140005e04  mov r9d, edx
140005e07  dec r9
140005e0a  shr r9, 0x5
140005e0e  inc r9
140005e11  mov r8d, r9d
140005e14  and r8d, 0x3
140005e18  cmp edx, 0x61
140005e1b  jae 0x140005e29 <.text+0x4e29>
140005e1d  xor edx, edx
140005e1f  xor eax, eax
140005e21  jmp 0x140005ee1 <.text+0x4ee1>
140005e26  xor eax, eax
140005e28  ret
140005e29  and r9, -0x4
140005e2d  xor edx, edx
140005e2f  vpbroadcastd ymm0, dword ptr [rip + 0x1e68c] # 0x1400244c4
140005e38  vpbroadcastd ymm1, dword ptr [rip + 0x1e687] # 0x1400244c8
140005e41  vpbroadcastd ymm2, dword ptr [rip + 0x1e676] # 0x1400244c0
140005e4a  xor eax, eax
140005e4c  nop dword ptr [rax]
140005e50  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x1]
140005e56  vpcmpeqb ymm3, ymm3, ymm1
140005e5a  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx]
140005e5f  vpand ymm3, ymm4, ymm3
140005e63  vpmovmskb r10d, ymm3
140005e67  popcnt r10d, r10d
140005e6c  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x21]
140005e72  add rax, r10
140005e75  vpcmpeqb ymm3, ymm3, ymm1
140005e79  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx + 0x20]
140005e7f  vpand ymm3, ymm4, ymm3
140005e83  vpmovmskb r10d, ymm3
140005e87  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x41]
140005e8d  popcnt r10d, r10d
140005e92  vpcmpeqb ymm3, ymm3, ymm1
140005e96  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx + 0x40]
140005e9c  vpand ymm3, ymm4, ymm3
140005ea0  vpmovmskb r11d, ymm3
140005ea4  popcnt r11d, r11d
140005ea9  add r11, r10
140005eac  add r11, rax
140005eaf  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x61]
140005eb5  vpcmpeqb ymm3, ymm3, ymm1
140005eb9  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx + 0x60]
140005ebf  vpand ymm3, ymm4, ymm3
140005ec3  vpmovmskb eax, ymm3
140005ec7  popcnt eax, eax
140005ecb  add rax, r11
140005ece  sub rdx, -0x80
140005ed2  add r9, -0x4
140005ed6  jne 0x140005e50 <.text+0x4e50>
140005edc  test r8, r8
140005edf  je 0x140005f38 <.text+0x4f38>
140005ee1  add rcx, rdx
140005ee4  inc rcx
140005ee7  shl r8d, 0x5
140005eeb  xor edx, edx
140005eed  vpbroadcastd ymm0, dword ptr [rip + 0x1e5ce] # 0x1400244c4
140005ef6  vpbroadcastd ymm1, dword ptr [rip + 0x1e5c9] # 0x1400244c8
140005eff  vpbroadcastd ymm2, dword ptr [rip + 0x1e5b8] # 0x1400244c0
140005f08  nop dword ptr [rax + rax]
140005f10  vpand ymm3, ymm0, ymmword ptr [rcx + rdx]
140005f15  vpcmpeqb ymm3, ymm3, ymm1
140005f19  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx - 0x1]
140005f1f  vpand ymm3, ymm4, ymm3
140005f23  vpmovmskb r9d, ymm3
140005f27  popcnt r9d, r9d
140005f2c  add rax, r9
140005f2f  add rdx, 0x20
140005f33  cmp r8, rdx
140005f36  jne 0x140005f10 <.text+0x4f10>
140005f38  vzeroupper
140005f3b  ret
140005f3c  nop dword ptr [rax]
