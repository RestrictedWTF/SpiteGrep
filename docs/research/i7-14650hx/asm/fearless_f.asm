140004b40  push rsi
140004b41  push rdi
140004b42  sub rsp, 0x18
140004b46  vmovdqa xmmword ptr [rsp], xmm6
140004b4b  cmp edx, 0x20
140004b4e  jae 0x140004b57 <.text+0x3b57>
140004b50  xor eax, eax
140004b52  jmp 0x140004ca9 <.text+0x3ca9>
140004b57  movsxd rax, edx
140004b5a  add rax, -0x20
140004b5e  mov r9, rax
140004b61  shr r9, 0x5
140004b65  inc r9
140004b68  mov edx, r9d
140004b6b  and edx, 0x3
140004b6e  cmp rax, 0x60
140004b72  jae 0x140004b7e <.text+0x3b7e>
140004b74  xor r8d, r8d
140004b77  xor eax, eax
140004b79  jmp 0x140004c50 <.text+0x3c50>
140004b7e  and r9, -0x4
140004b82  xor r8d, r8d
140004b85  vpbroadcastd ymm0, dword ptr [rip + 0x1f87e] # 0x14002440c
140004b8e  vpbroadcastd ymm1, dword ptr [rip + 0x1f871] # 0x140024408
140004b97  xor eax, eax
140004b99  nop dword ptr [rax]
140004ba0  vmovdqu ymm3, ymmword ptr [rcx]
140004ba4  vmovdqu ymm4, ymmword ptr [rcx + 0x20]
140004ba9  vmovdqu ymm5, ymmword ptr [rcx + 0x40]
140004bae  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140004bb3  vpcmpeqb ymm6, ymm3, ymm0
140004bb7  vpmovmskb r10d, ymm6
140004bbb  vpcmpeqb ymm3, ymm3, ymm1
140004bbf  vpmovmskb r11d, ymm3
140004bc3  popcnt r10d, r10d
140004bc8  add r8, r10
140004bcb  xor r10d, r10d
140004bce  popcnt r10d, r11d
140004bd3  add rax, r10
140004bd6  vpcmpeqb ymm3, ymm4, ymm0
140004bda  vpmovmskb r10d, ymm3
140004bde  vpcmpeqb ymm3, ymm4, ymm1
140004be2  vpmovmskb r11d, ymm3
140004be6  popcnt r10d, r10d
140004beb  popcnt r11d, r11d
140004bf0  vpcmpeqb ymm3, ymm5, ymm0
140004bf4  vpmovmskb esi, ymm3
140004bf8  vpcmpeqb ymm3, ymm5, ymm1
140004bfc  vpmovmskb edi, ymm3
140004c00  popcnt esi, esi
140004c04  add rsi, r10
140004c07  add rsi, r8
140004c0a  xor r10d, r10d
140004c0d  popcnt r10d, edi
140004c12  add r10, r11
140004c15  add r10, rax
140004c18  sub rcx, -0x80
140004c1c  vpcmpeqb ymm3, ymm2, ymm0
140004c20  vpmovmskb eax, ymm3
140004c24  vpcmpeqb ymm2, ymm2, ymm1
140004c28  vpmovmskb r11d, ymm2
140004c2c  xor r8d, r8d
140004c2f  popcnt r8d, eax
140004c34  add r8, rsi
140004c37  xor eax, eax
140004c39  popcnt eax, r11d
140004c3e  add rax, r10
140004c41  add r9, -0x4
140004c45  jne 0x140004ba0 <.text+0x3ba0>
140004c4b  test rdx, rdx
140004c4e  je 0x140004ca2 <.text+0x3ca2>
140004c50  shl edx, 0x5
140004c53  xor r9d, r9d
140004c56  vpbroadcastd ymm0, dword ptr [rip + 0x1f7ad] # 0x14002440c
140004c5f  vpbroadcastd ymm1, dword ptr [rip + 0x1f7a0] # 0x140024408
140004c68  nop dword ptr [rax + rax]
140004c70  vmovdqu ymm2, ymmword ptr [rcx + r9]
140004c76  vpcmpeqb ymm3, ymm2, ymm0
140004c7a  vpmovmskb r10d, ymm3
140004c7e  vpcmpeqb ymm2, ymm2, ymm1
140004c82  vpmovmskb r11d, ymm2
140004c86  popcnt r10d, r10d
140004c8b  add r8, r10
140004c8e  xor r10d, r10d
140004c91  popcnt r10d, r11d
140004c96  add rax, r10
140004c99  add r9, 0x20
140004c9d  cmp rdx, r9
140004ca0  jne 0x140004c70 <.text+0x3c70>
140004ca2  shl rax, 0x20
140004ca6  or rax, r8
140004ca9  vmovaps xmm6, xmmword ptr [rsp]
140004cae  add rsp, 0x18
140004cb2  pop rdi
140004cb3  pop rsi
140004cb4  vzeroupper
140004cb7  ret
