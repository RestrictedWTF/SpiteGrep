140004200  cmp edx, 0x20
140004203  jb 0x1400043ca <.text+0x33ca>
140004209  movsxd rdx, edx
14000420c  add rdx, -0x20
140004210  mov r9, rdx
140004213  shr r9, 0x5
140004217  inc r9
14000421a  mov eax, r9d
14000421d  and eax, 0x7
140004220  cmp rdx, 0xe0
140004227  jae 0x140004230 <.text+0x3230>
140004229  xor edx, edx
14000422b  jmp 0x14000437b <.text+0x337b>
140004230  and r9, -0x8
140004234  xor edx, edx
140004236  vpbroadcastd ymm0, dword ptr [rip + 0x201cd] # 0x14002440c
14000423f  vpbroadcastd ymm1, dword ptr [rip + 0x201c0] # 0x140024408
140004248  nop dword ptr [rax + rax]
140004250  vmovdqu ymm2, ymmword ptr [rcx]
140004254  vpcmpeqb ymm3, ymm2, ymm0
140004258  vpmovmskb r10d, ymm3
14000425c  vpcmpeqb ymm2, ymm2, ymm1
140004260  vpmovmskb r11d, ymm2
140004264  shl r11, 0x20
140004268  or r11, r10
14000426b  mov qword ptr [r8 + 8*rdx], r11
14000426f  vmovdqu ymm2, ymmword ptr [rcx + 0x20]
140004274  vpcmpeqb ymm3, ymm2, ymm0
140004278  vpmovmskb r10d, ymm3
14000427c  vpcmpeqb ymm2, ymm2, ymm1
140004280  vpmovmskb r11d, ymm2
140004284  shl r11, 0x20
140004288  or r11, r10
14000428b  mov qword ptr [r8 + 8*rdx + 0x8], r11
140004290  vmovdqu ymm2, ymmword ptr [rcx + 0x40]
140004295  vpcmpeqb ymm3, ymm2, ymm0
140004299  vpmovmskb r10d, ymm3
14000429d  vpcmpeqb ymm2, ymm2, ymm1
1400042a1  vpmovmskb r11d, ymm2
1400042a5  shl r11, 0x20
1400042a9  or r11, r10
1400042ac  mov qword ptr [r8 + 8*rdx + 0x10], r11
1400042b1  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
1400042b6  vpcmpeqb ymm3, ymm2, ymm0
1400042ba  vpmovmskb r10d, ymm3
1400042be  vpcmpeqb ymm2, ymm2, ymm1
1400042c2  vpmovmskb r11d, ymm2
1400042c6  shl r11, 0x20
1400042ca  or r11, r10
1400042cd  mov qword ptr [r8 + 8*rdx + 0x18], r11
1400042d2  vmovdqu ymm2, ymmword ptr [rcx + 0x80]
1400042da  vpcmpeqb ymm3, ymm2, ymm0
1400042de  vpmovmskb r10d, ymm3
1400042e2  vpcmpeqb ymm2, ymm2, ymm1
1400042e6  vpmovmskb r11d, ymm2
1400042ea  shl r11, 0x20
1400042ee  or r11, r10
1400042f1  mov qword ptr [r8 + 8*rdx + 0x20], r11
1400042f6  vmovdqu ymm2, ymmword ptr [rcx + 0xa0]
1400042fe  vpcmpeqb ymm3, ymm2, ymm0
140004302  vpmovmskb r10d, ymm3
140004306  vpcmpeqb ymm2, ymm2, ymm1
14000430a  vpmovmskb r11d, ymm2
14000430e  shl r11, 0x20
140004312  or r11, r10
140004315  mov qword ptr [r8 + 8*rdx + 0x28], r11
14000431a  vmovdqu ymm2, ymmword ptr [rcx + 0xc0]
140004322  vpcmpeqb ymm3, ymm2, ymm0
140004326  vpmovmskb r10d, ymm3
14000432a  vpcmpeqb ymm2, ymm2, ymm1
14000432e  vpmovmskb r11d, ymm2
140004332  shl r11, 0x20
140004336  or r11, r10
140004339  mov qword ptr [r8 + 8*rdx + 0x30], r11
14000433e  vmovdqu ymm2, ymmword ptr [rcx + 0xe0]
140004346  add rcx, 0x100
14000434d  vpcmpeqb ymm3, ymm2, ymm0
140004351  vpmovmskb r10d, ymm3
140004355  vpcmpeqb ymm2, ymm2, ymm1
140004359  vpmovmskb r11d, ymm2
14000435d  shl r11, 0x20
140004361  or r11, r10
140004364  mov qword ptr [r8 + 8*rdx + 0x38], r11
140004369  add rdx, 0x8
14000436d  cmp r9, rdx
140004370  jne 0x140004250 <.text+0x3250>
140004376  test rax, rax
140004379  je 0x1400043ca <.text+0x33ca>
14000437b  lea rdx, [r8 + 8*rdx]
14000437f  shl eax, 0x3
140004382  xor r8d, r8d
140004385  vpbroadcastd ymm0, dword ptr [rip + 0x2007e] # 0x14002440c
14000438e  vpbroadcastd ymm1, dword ptr [rip + 0x20071] # 0x140024408
140004397  nop word ptr [rax + rax]
1400043a0  vmovdqu ymm2, ymmword ptr [rcx + 4*r8]
1400043a6  vpcmpeqb ymm3, ymm2, ymm0
1400043aa  vpmovmskb r9d, ymm3
1400043ae  vpcmpeqb ymm2, ymm2, ymm1
1400043b2  vpmovmskb r10d, ymm2
1400043b6  shl r10, 0x20
1400043ba  or r10, r9
1400043bd  mov qword ptr [rdx + r8], r10
1400043c1  add r8, 0x8
1400043c5  cmp rax, r8
1400043c8  jne 0x1400043a0 <.text+0x33a0>
1400043ca  xor eax, eax
1400043cc  vzeroupper
1400043cf  ret
