140005190  push rsi
140005191  push rdi
140005192  sub rsp, 0x18
140005196  vmovdqa xmmword ptr [rsp], xmm6
14000519b  cmp edx, 0x20
14000519e  jae 0x1400051a7 <.text+0x41a7>
1400051a0  xor eax, eax
1400051a2  jmp 0x1400052f9 <.text+0x42f9>
1400051a7  movsxd rax, edx
1400051aa  add rax, -0x20
1400051ae  mov r9, rax
1400051b1  shr r9, 0x5
1400051b5  inc r9
1400051b8  mov edx, r9d
1400051bb  and edx, 0x3
1400051be  cmp rax, 0x60
1400051c2  jae 0x1400051ce <.text+0x41ce>
1400051c4  xor r8d, r8d
1400051c7  xor eax, eax
1400051c9  jmp 0x1400052a0 <.text+0x42a0>
1400051ce  and r9, -0x4
1400051d2  xor r8d, r8d
1400051d5  vpbroadcastd ymm0, dword ptr [rip + 0x1f22e] # 0x14002440c
1400051de  vpbroadcastd ymm1, dword ptr [rip + 0x1f221] # 0x140024408
1400051e7  xor eax, eax
1400051e9  nop dword ptr [rax]
1400051f0  vmovdqu ymm3, ymmword ptr [rcx]
1400051f4  vmovdqu ymm4, ymmword ptr [rcx + 0x20]
1400051f9  vmovdqu ymm5, ymmword ptr [rcx + 0x40]
1400051fe  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140005203  vpcmpeqb ymm6, ymm3, ymm0
140005207  vpmovmskb r10d, ymm6
14000520b  vpcmpeqb ymm3, ymm3, ymm1
14000520f  vpmovmskb r11d, ymm3
140005213  popcnt r10d, r10d
140005218  add r8, r10
14000521b  xor r10d, r10d
14000521e  popcnt r10d, r11d
140005223  add rax, r10
140005226  vpcmpeqb ymm3, ymm4, ymm0
14000522a  vpmovmskb r10d, ymm3
14000522e  vpcmpeqb ymm3, ymm4, ymm1
140005232  vpmovmskb r11d, ymm3
140005236  popcnt r10d, r10d
14000523b  popcnt r11d, r11d
140005240  vpcmpeqb ymm3, ymm5, ymm0
140005244  vpmovmskb esi, ymm3
140005248  vpcmpeqb ymm3, ymm5, ymm1
14000524c  vpmovmskb edi, ymm3
140005250  popcnt esi, esi
140005254  add rsi, r10
140005257  add rsi, r8
14000525a  xor r10d, r10d
14000525d  popcnt r10d, edi
140005262  add r10, r11
140005265  add r10, rax
140005268  sub rcx, -0x80
14000526c  vpcmpeqb ymm3, ymm2, ymm0
140005270  vpmovmskb eax, ymm3
140005274  vpcmpeqb ymm2, ymm2, ymm1
140005278  vpmovmskb r11d, ymm2
14000527c  xor r8d, r8d
14000527f  popcnt r8d, eax
140005284  add r8, rsi
140005287  xor eax, eax
140005289  popcnt eax, r11d
14000528e  add rax, r10
140005291  add r9, -0x4
140005295  jne 0x1400051f0 <.text+0x41f0>
14000529b  test rdx, rdx
14000529e  je 0x1400052f2 <.text+0x42f2>
1400052a0  shl edx, 0x5
1400052a3  xor r9d, r9d
1400052a6  vpbroadcastd ymm0, dword ptr [rip + 0x1f15d] # 0x14002440c
1400052af  vpbroadcastd ymm1, dword ptr [rip + 0x1f150] # 0x140024408
1400052b8  nop dword ptr [rax + rax]
1400052c0  vmovdqu ymm2, ymmword ptr [rcx + r9]
1400052c6  vpcmpeqb ymm3, ymm2, ymm0
1400052ca  vpmovmskb r10d, ymm3
1400052ce  vpcmpeqb ymm2, ymm2, ymm1
1400052d2  vpmovmskb r11d, ymm2
1400052d6  popcnt r10d, r10d
1400052db  add r8, r10
1400052de  xor r10d, r10d
1400052e1  popcnt r10d, r11d
1400052e6  add rax, r10
1400052e9  add r9, 0x20
1400052ed  cmp rdx, r9
1400052f0  jne 0x1400052c0 <.text+0x42c0>
1400052f2  shl rax, 0x20
1400052f6  or rax, r8
1400052f9  vmovaps xmm6, xmmword ptr [rsp]
1400052fe  add rsp, 0x18
140005302  pop rdi
140005303  pop rsi
140005304  vzeroupper
140005307  ret
