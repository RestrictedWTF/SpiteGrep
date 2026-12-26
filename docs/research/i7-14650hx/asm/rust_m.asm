140005310  cmp edx, 0x20
140005313  jb 0x1400054da <.text+0x44da>
140005319  movsxd rdx, edx
14000531c  add rdx, -0x20
140005320  mov r9, rdx
140005323  shr r9, 0x5
140005327  inc r9
14000532a  mov eax, r9d
14000532d  and eax, 0x7
140005330  cmp rdx, 0xe0
140005337  jae 0x140005340 <.text+0x4340>
140005339  xor edx, edx
14000533b  jmp 0x14000548b <.text+0x448b>
140005340  and r9, -0x8
140005344  xor edx, edx
140005346  vpbroadcastd ymm0, dword ptr [rip + 0x1f0bd] # 0x14002440c
14000534f  vpbroadcastd ymm1, dword ptr [rip + 0x1f0b0] # 0x140024408
140005358  nop dword ptr [rax + rax]
140005360  vmovdqu ymm2, ymmword ptr [rcx]
140005364  vpcmpeqb ymm3, ymm2, ymm0
140005368  vpmovmskb r10d, ymm3
14000536c  vpcmpeqb ymm2, ymm2, ymm1
140005370  vpmovmskb r11d, ymm2
140005374  shl r11, 0x20
140005378  or r11, r10
14000537b  mov qword ptr [r8 + 8*rdx], r11
14000537f  vmovdqu ymm2, ymmword ptr [rcx + 0x20]
140005384  vpcmpeqb ymm3, ymm2, ymm0
140005388  vpmovmskb r10d, ymm3
14000538c  vpcmpeqb ymm2, ymm2, ymm1
140005390  vpmovmskb r11d, ymm2
140005394  shl r11, 0x20
140005398  or r11, r10
14000539b  mov qword ptr [r8 + 8*rdx + 0x8], r11
1400053a0  vmovdqu ymm2, ymmword ptr [rcx + 0x40]
1400053a5  vpcmpeqb ymm3, ymm2, ymm0
1400053a9  vpmovmskb r10d, ymm3
1400053ad  vpcmpeqb ymm2, ymm2, ymm1
1400053b1  vpmovmskb r11d, ymm2
1400053b5  shl r11, 0x20
1400053b9  or r11, r10
1400053bc  mov qword ptr [r8 + 8*rdx + 0x10], r11
1400053c1  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
1400053c6  vpcmpeqb ymm3, ymm2, ymm0
1400053ca  vpmovmskb r10d, ymm3
1400053ce  vpcmpeqb ymm2, ymm2, ymm1
1400053d2  vpmovmskb r11d, ymm2
1400053d6  shl r11, 0x20
1400053da  or r11, r10
1400053dd  mov qword ptr [r8 + 8*rdx + 0x18], r11
1400053e2  vmovdqu ymm2, ymmword ptr [rcx + 0x80]
1400053ea  vpcmpeqb ymm3, ymm2, ymm0
1400053ee  vpmovmskb r10d, ymm3
1400053f2  vpcmpeqb ymm2, ymm2, ymm1
1400053f6  vpmovmskb r11d, ymm2
1400053fa  shl r11, 0x20
1400053fe  or r11, r10
140005401  mov qword ptr [r8 + 8*rdx + 0x20], r11
140005406  vmovdqu ymm2, ymmword ptr [rcx + 0xa0]
14000540e  vpcmpeqb ymm3, ymm2, ymm0
140005412  vpmovmskb r10d, ymm3
140005416  vpcmpeqb ymm2, ymm2, ymm1
14000541a  vpmovmskb r11d, ymm2
14000541e  shl r11, 0x20
140005422  or r11, r10
140005425  mov qword ptr [r8 + 8*rdx + 0x28], r11
14000542a  vmovdqu ymm2, ymmword ptr [rcx + 0xc0]
140005432  vpcmpeqb ymm3, ymm2, ymm0
140005436  vpmovmskb r10d, ymm3
14000543a  vpcmpeqb ymm2, ymm2, ymm1
14000543e  vpmovmskb r11d, ymm2
140005442  shl r11, 0x20
140005446  or r11, r10
140005449  mov qword ptr [r8 + 8*rdx + 0x30], r11
14000544e  vmovdqu ymm2, ymmword ptr [rcx + 0xe0]
140005456  add rcx, 0x100
14000545d  vpcmpeqb ymm3, ymm2, ymm0
140005461  vpmovmskb r10d, ymm3
140005465  vpcmpeqb ymm2, ymm2, ymm1
140005469  vpmovmskb r11d, ymm2
14000546d  shl r11, 0x20
140005471  or r11, r10
140005474  mov qword ptr [r8 + 8*rdx + 0x38], r11
140005479  add rdx, 0x8
14000547d  cmp r9, rdx
140005480  jne 0x140005360 <.text+0x4360>
140005486  test rax, rax
140005489  je 0x1400054da <.text+0x44da>
14000548b  lea rdx, [r8 + 8*rdx]
14000548f  shl eax, 0x3
140005492  xor r8d, r8d
140005495  vpbroadcastd ymm0, dword ptr [rip + 0x1ef6e] # 0x14002440c
14000549e  vpbroadcastd ymm1, dword ptr [rip + 0x1ef61] # 0x140024408
1400054a7  nop word ptr [rax + rax]
1400054b0  vmovdqu ymm2, ymmword ptr [rcx + 4*r8]
1400054b6  vpcmpeqb ymm3, ymm2, ymm0
1400054ba  vpmovmskb r9d, ymm3
1400054be  vpcmpeqb ymm2, ymm2, ymm1
1400054c2  vpmovmskb r10d, ymm2
1400054c6  shl r10, 0x20
1400054ca  or r10, r9
1400054cd  mov qword ptr [rdx + r8], r10
1400054d1  add r8, 0x8
1400054d5  cmp rax, r8
1400054d8  jne 0x1400054b0 <.text+0x44b0>
1400054da  xor eax, eax
1400054dc  vzeroupper
1400054df  ret
