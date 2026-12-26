140005e20  push rsi
140005e21  sub rsp, 0x20
140005e25  movsxd rax, edx
140005e28  mov r8, rax
140005e2b  inc r8
140005e2e  je 0x140005f83 <.text+0x4f83>
140005e34  shr rax, 0x5
140005e38  shr r8, 0x5
140005e3c  cmp r8, rax
140005e3f  cmovae r8, rax
140005e43  test r8, r8
140005e46  je 0x140005e5e <.text+0x4e5e>
140005e48  mov edx, r8d
140005e4b  and edx, 0x3
140005e4e  cmp r8, 0x4
140005e52  jae 0x140005e66 <.text+0x4e66>
140005e54  xor eax, eax
140005e56  xor r9d, r9d
140005e59  jmp 0x140005f23 <.text+0x4f23>
140005e5e  xor eax, eax
140005e60  add rsp, 0x20
140005e64  pop rsi
140005e65  ret
140005e66  and r8, -0x4
140005e6a  lea r10, [rcx + 0x61]
140005e6e  xor eax, eax
140005e70  vpbroadcastd ymm0, dword ptr [rip + 0x1e647] # 0x1400244c0
140005e79  vpbroadcastd ymm1, dword ptr [rip + 0x1e642] # 0x1400244c4
140005e82  vpbroadcastd ymm2, dword ptr [rip + 0x1e63d] # 0x1400244c8
140005e8b  xor r9d, r9d
140005e8e  nop
140005e90  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x61]
140005e96  vpand ymm4, ymm1, ymmword ptr [r10 - 0x60]
140005e9c  vpcmpeqb ymm4, ymm4, ymm2
140005ea0  vpand ymm3, ymm3, ymm4
140005ea4  vpmovmskb r11d, ymm3
140005ea8  popcnt r11d, r11d
140005ead  add rax, r11
140005eb0  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x41]
140005eb6  vpand ymm4, ymm1, ymmword ptr [r10 - 0x40]
140005ebc  vpcmpeqb ymm4, ymm4, ymm2
140005ec0  vpand ymm3, ymm3, ymm4
140005ec4  vpmovmskb r11d, ymm3
140005ec8  popcnt r11d, r11d
140005ecd  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x21]
140005ed3  vpand ymm4, ymm1, ymmword ptr [r10 - 0x20]
140005ed9  vpcmpeqb ymm4, ymm4, ymm2
140005edd  vpand ymm3, ymm3, ymm4
140005ee1  vpmovmskb esi, ymm3
140005ee5  popcnt esi, esi
140005ee9  add rsi, r11
140005eec  add rsi, rax
140005eef  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x1]
140005ef5  vpand ymm4, ymm1, ymmword ptr [r10]
140005efa  add r9, 0x4
140005efe  vpcmpeqb ymm4, ymm4, ymm2
140005f02  vpand ymm3, ymm3, ymm4
140005f06  vpmovmskb eax, ymm3
140005f0a  popcnt eax, eax
140005f0e  add rax, rsi
140005f11  sub r10, -0x80
140005f15  cmp r8, r9
140005f18  jne 0x140005e90 <.text+0x4e90>
140005f1e  test rdx, rdx
140005f21  je 0x140005f7a <.text+0x4f7a>
140005f23  shl r9, 0x5
140005f27  add rcx, r9
140005f2a  inc rcx
140005f2d  shl edx, 0x5
140005f30  xor r8d, r8d
140005f33  vpbroadcastd ymm0, dword ptr [rip + 0x1e584] # 0x1400244c0
140005f3c  vpbroadcastd ymm1, dword ptr [rip + 0x1e57f] # 0x1400244c4
140005f45  vpbroadcastd ymm2, dword ptr [rip + 0x1e57a] # 0x1400244c8
140005f4e  nop
140005f50  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + r8 - 0x1]
140005f57  vpand ymm4, ymm1, ymmword ptr [rcx + r8]
140005f5d  vpcmpeqb ymm4, ymm4, ymm2
140005f61  vpand ymm3, ymm3, ymm4
140005f65  vpmovmskb r9d, ymm3
140005f69  popcnt r9d, r9d
140005f6e  add rax, r9
140005f71  add r8, 0x20
140005f75  cmp rdx, r8
140005f78  jne 0x140005f50 <.text+0x4f50>
140005f7a  add rsp, 0x20
140005f7e  pop rsi
140005f7f  vzeroupper
140005f82  ret
140005f83  lea r9, [rip + 0x1e96e] # 0x1400248f8
140005f8a  mov ecx, 0x1
140005f8f  xor edx, edx
140005f91  xor r8d, r8d
140005f94  call 0x140023c40 <.text+0x22c40>
140005f99  ud2
