140005060  push rsi
140005061  push rdi
140005062  sub rsp, 0x18
140005066  vmovdqa xmmword ptr [rsp], xmm6
14000506b  cmp edx, 0x20
14000506e  jae 0x140005077 <.text+0x4077>
140005070  xor eax, eax
140005072  jmp 0x1400051c9 <.text+0x41c9>
140005077  movsxd rax, edx
14000507a  add rax, -0x20
14000507e  mov r9, rax
140005081  shr r9, 0x5
140005085  inc r9
140005088  mov edx, r9d
14000508b  and edx, 0x3
14000508e  cmp rax, 0x60
140005092  jae 0x14000509e <.text+0x409e>
140005094  xor r8d, r8d
140005097  xor eax, eax
140005099  jmp 0x140005170 <.text+0x4170>
14000509e  and r9, -0x4
1400050a2  xor r8d, r8d
1400050a5  vpbroadcastd ymm0, dword ptr [rip + 0x1f35e] # 0x14002440c
1400050ae  vpbroadcastd ymm1, dword ptr [rip + 0x1f351] # 0x140024408
1400050b7  xor eax, eax
1400050b9  nop dword ptr [rax]
1400050c0  vmovdqu ymm3, ymmword ptr [rcx]
1400050c4  vmovdqu ymm4, ymmword ptr [rcx + 0x20]
1400050c9  vmovdqu ymm5, ymmword ptr [rcx + 0x40]
1400050ce  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
1400050d3  vpcmpeqb ymm6, ymm3, ymm0
1400050d7  vpmovmskb r10d, ymm6
1400050db  vpcmpeqb ymm3, ymm3, ymm1
1400050df  vpmovmskb r11d, ymm3
1400050e3  popcnt r10d, r10d
1400050e8  add r8, r10
1400050eb  xor r10d, r10d
1400050ee  popcnt r10d, r11d
1400050f3  add rax, r10
1400050f6  vpcmpeqb ymm3, ymm4, ymm0
1400050fa  vpmovmskb r10d, ymm3
1400050fe  vpcmpeqb ymm3, ymm4, ymm1
140005102  vpmovmskb r11d, ymm3
140005106  popcnt r10d, r10d
14000510b  popcnt r11d, r11d
140005110  vpcmpeqb ymm3, ymm5, ymm0
140005114  vpmovmskb esi, ymm3
140005118  vpcmpeqb ymm3, ymm5, ymm1
14000511c  vpmovmskb edi, ymm3
140005120  popcnt esi, esi
140005124  add rsi, r10
140005127  add rsi, r8
14000512a  xor r10d, r10d
14000512d  popcnt r10d, edi
140005132  add r10, r11
140005135  add r10, rax
140005138  sub rcx, -0x80
14000513c  vpcmpeqb ymm3, ymm2, ymm0
140005140  vpmovmskb eax, ymm3
140005144  vpcmpeqb ymm2, ymm2, ymm1
140005148  vpmovmskb r11d, ymm2
14000514c  xor r8d, r8d
14000514f  popcnt r8d, eax
140005154  add r8, rsi
140005157  xor eax, eax
140005159  popcnt eax, r11d
14000515e  add rax, r10
140005161  add r9, -0x4
140005165  jne 0x1400050c0 <.text+0x40c0>
14000516b  test rdx, rdx
14000516e  je 0x1400051c2 <.text+0x41c2>
140005170  shl edx, 0x5
140005173  xor r9d, r9d
140005176  vpbroadcastd ymm0, dword ptr [rip + 0x1f28d] # 0x14002440c
14000517f  vpbroadcastd ymm1, dword ptr [rip + 0x1f280] # 0x140024408
140005188  nop dword ptr [rax + rax]
140005190  vmovdqu ymm2, ymmword ptr [rcx + r9]
140005196  vpcmpeqb ymm3, ymm2, ymm0
14000519a  vpmovmskb r10d, ymm3
14000519e  vpcmpeqb ymm2, ymm2, ymm1
1400051a2  vpmovmskb r11d, ymm2
1400051a6  popcnt r10d, r10d
1400051ab  add r8, r10
1400051ae  xor r10d, r10d
1400051b1  popcnt r10d, r11d
1400051b6  add rax, r10
1400051b9  add r9, 0x20
1400051bd  cmp rdx, r9
1400051c0  jne 0x140005190 <.text+0x4190>
1400051c2  shl rax, 0x20
1400051c6  or rax, r8
1400051c9  vmovaps xmm6, xmmword ptr [rsp]
1400051ce  add rsp, 0x18
1400051d2  pop rdi
1400051d3  pop rsi
1400051d4  vzeroupper
1400051d7  ret
