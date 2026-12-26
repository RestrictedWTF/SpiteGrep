140004080  push rsi
140004081  push rdi
140004082  sub rsp, 0x18
140004086  vmovdqa xmmword ptr [rsp], xmm6
14000408b  cmp edx, 0x20
14000408e  jae 0x140004097 <.text+0x3097>
140004090  xor eax, eax
140004092  jmp 0x1400041e9 <.text+0x31e9>
140004097  movsxd rax, edx
14000409a  add rax, -0x20
14000409e  mov r9, rax
1400040a1  shr r9, 0x5
1400040a5  inc r9
1400040a8  mov edx, r9d
1400040ab  and edx, 0x3
1400040ae  cmp rax, 0x60
1400040b2  jae 0x1400040be <.text+0x30be>
1400040b4  xor r8d, r8d
1400040b7  xor eax, eax
1400040b9  jmp 0x140004190 <.text+0x3190>
1400040be  and r9, -0x4
1400040c2  xor r8d, r8d
1400040c5  vpbroadcastd ymm0, dword ptr [rip + 0x2033e] # 0x14002440c
1400040ce  vpbroadcastd ymm1, dword ptr [rip + 0x20331] # 0x140024408
1400040d7  xor eax, eax
1400040d9  nop dword ptr [rax]
1400040e0  vmovdqu ymm3, ymmword ptr [rcx]
1400040e4  vmovdqu ymm4, ymmword ptr [rcx + 0x20]
1400040e9  vmovdqu ymm5, ymmword ptr [rcx + 0x40]
1400040ee  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
1400040f3  vpcmpeqb ymm6, ymm3, ymm0
1400040f7  vpmovmskb r10d, ymm6
1400040fb  vpcmpeqb ymm3, ymm3, ymm1
1400040ff  vpmovmskb r11d, ymm3
140004103  popcnt r10d, r10d
140004108  add r8, r10
14000410b  xor r10d, r10d
14000410e  popcnt r10d, r11d
140004113  add rax, r10
140004116  vpcmpeqb ymm3, ymm4, ymm0
14000411a  vpmovmskb r10d, ymm3
14000411e  vpcmpeqb ymm3, ymm4, ymm1
140004122  vpmovmskb r11d, ymm3
140004126  popcnt r10d, r10d
14000412b  popcnt r11d, r11d
140004130  vpcmpeqb ymm3, ymm5, ymm0
140004134  vpmovmskb esi, ymm3
140004138  vpcmpeqb ymm3, ymm5, ymm1
14000413c  vpmovmskb edi, ymm3
140004140  popcnt esi, esi
140004144  add rsi, r10
140004147  add rsi, r8
14000414a  xor r10d, r10d
14000414d  popcnt r10d, edi
140004152  add r10, r11
140004155  add r10, rax
140004158  sub rcx, -0x80
14000415c  vpcmpeqb ymm3, ymm2, ymm0
140004160  vpmovmskb eax, ymm3
140004164  vpcmpeqb ymm2, ymm2, ymm1
140004168  vpmovmskb r11d, ymm2
14000416c  xor r8d, r8d
14000416f  popcnt r8d, eax
140004174  add r8, rsi
140004177  xor eax, eax
140004179  popcnt eax, r11d
14000417e  add rax, r10
140004181  add r9, -0x4
140004185  jne 0x1400040e0 <.text+0x30e0>
14000418b  test rdx, rdx
14000418e  je 0x1400041e2 <.text+0x31e2>
140004190  shl edx, 0x5
140004193  xor r9d, r9d
140004196  vpbroadcastd ymm0, dword ptr [rip + 0x2026d] # 0x14002440c
14000419f  vpbroadcastd ymm1, dword ptr [rip + 0x20260] # 0x140024408
1400041a8  nop dword ptr [rax + rax]
1400041b0  vmovdqu ymm2, ymmword ptr [rcx + r9]
1400041b6  vpcmpeqb ymm3, ymm2, ymm0
1400041ba  vpmovmskb r10d, ymm3
1400041be  vpcmpeqb ymm2, ymm2, ymm1
1400041c2  vpmovmskb r11d, ymm2
1400041c6  popcnt r10d, r10d
1400041cb  add r8, r10
1400041ce  xor r10d, r10d
1400041d1  popcnt r10d, r11d
1400041d6  add rax, r10
1400041d9  add r9, 0x20
1400041dd  cmp rdx, r9
1400041e0  jne 0x1400041b0 <.text+0x31b0>
1400041e2  shl rax, 0x20
1400041e6  or rax, r8
1400041e9  vmovaps xmm6, xmmword ptr [rsp]
1400041ee  add rsp, 0x18
1400041f2  pop rdi
1400041f3  pop rsi
1400041f4  vzeroupper
1400041f7  ret
