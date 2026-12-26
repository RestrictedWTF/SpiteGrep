140005c80  push rsi
140005c81  push rdi
140005c82  push rbx
140005c83  sub rsp, 0x10
140005c87  vmovdqa xmmword ptr [rsp], xmm6
140005c8c  test edx, edx
140005c8e  jle 0x140005cb5 <.text+0x4cb5>
140005c90  mov r10d, edx
140005c93  dec r10
140005c96  shr r10, 0x5
140005c9a  inc r10
140005c9d  mov r8d, r10d
140005ca0  and r8d, 0x3
140005ca4  cmp edx, 0x61
140005ca7  jae 0x140005cbc <.text+0x4cbc>
140005ca9  xor r9d, r9d
140005cac  xor edx, edx
140005cae  xor eax, eax
140005cb0  jmp 0x140005d94 <.text+0x4d94>
140005cb5  xor eax, eax
140005cb7  jmp 0x140005de9 <.text+0x4de9>
140005cbc  and r10, -0x4
140005cc0  xor r9d, r9d
140005cc3  vpbroadcastd ymm0, dword ptr [rip + 0x1e740] # 0x14002440c
140005ccc  vpbroadcastd ymm1, dword ptr [rip + 0x1e733] # 0x140024408
140005cd5  xor edx, edx
140005cd7  xor eax, eax
140005cd9  nop dword ptr [rax]
140005ce0  vmovdqu ymm3, ymmword ptr [rcx + r9]
140005ce6  vmovdqu ymm4, ymmword ptr [rcx + r9 + 0x20]
140005ced  vmovdqu ymm5, ymmword ptr [rcx + r9 + 0x40]
140005cf4  vmovdqu ymm2, ymmword ptr [rcx + r9 + 0x60]
140005cfb  vpcmpeqb ymm6, ymm3, ymm0
140005cff  vpmovmskb r11d, ymm6
140005d03  vpcmpeqb ymm3, ymm3, ymm1
140005d07  vpmovmskb esi, ymm3
140005d0b  popcnt r11d, r11d
140005d10  add rdx, r11
140005d13  xor r11d, r11d
140005d16  popcnt r11d, esi
140005d1b  add rax, r11
140005d1e  vpcmpeqb ymm3, ymm4, ymm0
140005d22  vpmovmskb r11d, ymm3
140005d26  vpcmpeqb ymm3, ymm4, ymm1
140005d2a  vpmovmskb esi, ymm3
140005d2e  popcnt r11d, r11d
140005d33  popcnt esi, esi
140005d37  vpcmpeqb ymm3, ymm5, ymm0
140005d3b  vpmovmskb edi, ymm3
140005d3f  vpcmpeqb ymm3, ymm5, ymm1
140005d43  vpmovmskb ebx, ymm3
140005d47  popcnt edi, edi
140005d4b  add rdi, r11
140005d4e  add rdi, rdx
140005d51  xor r11d, r11d
140005d54  popcnt r11d, ebx
140005d59  add r11, rsi
140005d5c  add r11, rax
140005d5f  vpcmpeqb ymm3, ymm2, ymm0
140005d63  vpmovmskb eax, ymm3
140005d67  vpcmpeqb ymm2, ymm2, ymm1
140005d6b  vpmovmskb esi, ymm2
140005d6f  xor edx, edx
140005d71  popcnt edx, eax
140005d75  add rdx, rdi
140005d78  xor eax, eax
140005d7a  popcnt eax, esi
140005d7e  add rax, r11
140005d81  sub r9, -0x80
140005d85  add r10, -0x4
140005d89  jne 0x140005ce0 <.text+0x4ce0>
140005d8f  test r8, r8
140005d92  je 0x140005de2 <.text+0x4de2>
140005d94  add rcx, r9
140005d97  shl r8d, 0x5
140005d9b  xor r9d, r9d
140005d9e  vpbroadcastd ymm0, dword ptr [rip + 0x1e665] # 0x14002440c
140005da7  vpbroadcastd ymm1, dword ptr [rip + 0x1e658] # 0x140024408
140005db0  vmovdqu ymm2, ymmword ptr [rcx + r9]
140005db6  vpcmpeqb ymm3, ymm2, ymm0
140005dba  vpmovmskb r10d, ymm3
140005dbe  vpcmpeqb ymm2, ymm2, ymm1
140005dc2  vpmovmskb r11d, ymm2
140005dc6  popcnt r10d, r10d
140005dcb  add rdx, r10
140005dce  xor r10d, r10d
140005dd1  popcnt r10d, r11d
140005dd6  add rax, r10
140005dd9  add r9, 0x20
140005ddd  cmp r8, r9
140005de0  jne 0x140005db0 <.text+0x4db0>
140005de2  shl rax, 0x20
140005de6  or rax, rdx
140005de9  vmovaps xmm6, xmmword ptr [rsp]
140005dee  add rsp, 0x10
140005df2  pop rbx
140005df3  pop rdi
140005df4  pop rsi
140005df5  vzeroupper
140005df8  ret
140005df9  nop dword ptr [rax]
