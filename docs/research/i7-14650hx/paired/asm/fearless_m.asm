1400051e0  cmp edx, 0x20
1400051e3  jb 0x1400053aa <.text+0x43aa>
1400051e9  movsxd rdx, edx
1400051ec  add rdx, -0x20
1400051f0  mov r9, rdx
1400051f3  shr r9, 0x5
1400051f7  inc r9
1400051fa  mov eax, r9d
1400051fd  and eax, 0x7
140005200  cmp rdx, 0xe0
140005207  jae 0x140005210 <.text+0x4210>
140005209  xor edx, edx
14000520b  jmp 0x14000535b <.text+0x435b>
140005210  and r9, -0x8
140005214  xor edx, edx
140005216  vpbroadcastd ymm0, dword ptr [rip + 0x1f1ed] # 0x14002440c
14000521f  vpbroadcastd ymm1, dword ptr [rip + 0x1f1e0] # 0x140024408
140005228  nop dword ptr [rax + rax]
140005230  vmovdqu ymm2, ymmword ptr [rcx]
140005234  vpcmpeqb ymm3, ymm2, ymm0
140005238  vpmovmskb r10d, ymm3
14000523c  vpcmpeqb ymm2, ymm2, ymm1
140005240  vpmovmskb r11d, ymm2
140005244  shl r11, 0x20
140005248  or r11, r10
14000524b  mov qword ptr [r8 + 8*rdx], r11
14000524f  vmovdqu ymm2, ymmword ptr [rcx + 0x20]
140005254  vpcmpeqb ymm3, ymm2, ymm0
140005258  vpmovmskb r10d, ymm3
14000525c  vpcmpeqb ymm2, ymm2, ymm1
140005260  vpmovmskb r11d, ymm2
140005264  shl r11, 0x20
140005268  or r11, r10
14000526b  mov qword ptr [r8 + 8*rdx + 0x8], r11
140005270  vmovdqu ymm2, ymmword ptr [rcx + 0x40]
140005275  vpcmpeqb ymm3, ymm2, ymm0
140005279  vpmovmskb r10d, ymm3
14000527d  vpcmpeqb ymm2, ymm2, ymm1
140005281  vpmovmskb r11d, ymm2
140005285  shl r11, 0x20
140005289  or r11, r10
14000528c  mov qword ptr [r8 + 8*rdx + 0x10], r11
140005291  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140005296  vpcmpeqb ymm3, ymm2, ymm0
14000529a  vpmovmskb r10d, ymm3
14000529e  vpcmpeqb ymm2, ymm2, ymm1
1400052a2  vpmovmskb r11d, ymm2
1400052a6  shl r11, 0x20
1400052aa  or r11, r10
1400052ad  mov qword ptr [r8 + 8*rdx + 0x18], r11
1400052b2  vmovdqu ymm2, ymmword ptr [rcx + 0x80]
1400052ba  vpcmpeqb ymm3, ymm2, ymm0
1400052be  vpmovmskb r10d, ymm3
1400052c2  vpcmpeqb ymm2, ymm2, ymm1
1400052c6  vpmovmskb r11d, ymm2
1400052ca  shl r11, 0x20
1400052ce  or r11, r10
1400052d1  mov qword ptr [r8 + 8*rdx + 0x20], r11
1400052d6  vmovdqu ymm2, ymmword ptr [rcx + 0xa0]
1400052de  vpcmpeqb ymm3, ymm2, ymm0
1400052e2  vpmovmskb r10d, ymm3
1400052e6  vpcmpeqb ymm2, ymm2, ymm1
1400052ea  vpmovmskb r11d, ymm2
1400052ee  shl r11, 0x20
1400052f2  or r11, r10
1400052f5  mov qword ptr [r8 + 8*rdx + 0x28], r11
1400052fa  vmovdqu ymm2, ymmword ptr [rcx + 0xc0]
140005302  vpcmpeqb ymm3, ymm2, ymm0
140005306  vpmovmskb r10d, ymm3
14000530a  vpcmpeqb ymm2, ymm2, ymm1
14000530e  vpmovmskb r11d, ymm2
140005312  shl r11, 0x20
140005316  or r11, r10
140005319  mov qword ptr [r8 + 8*rdx + 0x30], r11
14000531e  vmovdqu ymm2, ymmword ptr [rcx + 0xe0]
140005326  add rcx, 0x100
14000532d  vpcmpeqb ymm3, ymm2, ymm0
140005331  vpmovmskb r10d, ymm3
140005335  vpcmpeqb ymm2, ymm2, ymm1
140005339  vpmovmskb r11d, ymm2
14000533d  shl r11, 0x20
140005341  or r11, r10
140005344  mov qword ptr [r8 + 8*rdx + 0x38], r11
140005349  add rdx, 0x8
14000534d  cmp r9, rdx
140005350  jne 0x140005230 <.text+0x4230>
140005356  test rax, rax
140005359  je 0x1400053aa <.text+0x43aa>
14000535b  lea rdx, [r8 + 8*rdx]
14000535f  shl eax, 0x3
140005362  xor r8d, r8d
140005365  vpbroadcastd ymm0, dword ptr [rip + 0x1f09e] # 0x14002440c
14000536e  vpbroadcastd ymm1, dword ptr [rip + 0x1f091] # 0x140024408
140005377  nop word ptr [rax + rax]
140005380  vmovdqu ymm2, ymmword ptr [rcx + 4*r8]
140005386  vpcmpeqb ymm3, ymm2, ymm0
14000538a  vpmovmskb r9d, ymm3
14000538e  vpcmpeqb ymm2, ymm2, ymm1
140005392  vpmovmskb r10d, ymm2
140005396  shl r10, 0x20
14000539a  or r10, r9
14000539d  mov qword ptr [rdx + r8], r10
1400053a1  add r8, 0x8
1400053a5  cmp rax, r8
1400053a8  jne 0x140005380 <.text+0x4380>
1400053aa  xor eax, eax
1400053ac  vzeroupper
1400053af  ret
