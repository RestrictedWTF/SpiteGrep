140004cc0  cmp edx, 0x20
140004cc3  jb 0x140004e8a <.text+0x3e8a>
140004cc9  movsxd rdx, edx
140004ccc  add rdx, -0x20
140004cd0  mov r9, rdx
140004cd3  shr r9, 0x5
140004cd7  inc r9
140004cda  mov eax, r9d
140004cdd  and eax, 0x7
140004ce0  cmp rdx, 0xe0
140004ce7  jae 0x140004cf0 <.text+0x3cf0>
140004ce9  xor edx, edx
140004ceb  jmp 0x140004e3b <.text+0x3e3b>
140004cf0  and r9, -0x8
140004cf4  xor edx, edx
140004cf6  vpbroadcastd ymm0, dword ptr [rip + 0x1f70d] # 0x14002440c
140004cff  vpbroadcastd ymm1, dword ptr [rip + 0x1f700] # 0x140024408
140004d08  nop dword ptr [rax + rax]
140004d10  vmovdqu ymm2, ymmword ptr [rcx]
140004d14  vpcmpeqb ymm3, ymm2, ymm0
140004d18  vpmovmskb r10d, ymm3
140004d1c  vpcmpeqb ymm2, ymm2, ymm1
140004d20  vpmovmskb r11d, ymm2
140004d24  shl r11, 0x20
140004d28  or r11, r10
140004d2b  mov qword ptr [r8 + 8*rdx], r11
140004d2f  vmovdqu ymm2, ymmword ptr [rcx + 0x20]
140004d34  vpcmpeqb ymm3, ymm2, ymm0
140004d38  vpmovmskb r10d, ymm3
140004d3c  vpcmpeqb ymm2, ymm2, ymm1
140004d40  vpmovmskb r11d, ymm2
140004d44  shl r11, 0x20
140004d48  or r11, r10
140004d4b  mov qword ptr [r8 + 8*rdx + 0x8], r11
140004d50  vmovdqu ymm2, ymmword ptr [rcx + 0x40]
140004d55  vpcmpeqb ymm3, ymm2, ymm0
140004d59  vpmovmskb r10d, ymm3
140004d5d  vpcmpeqb ymm2, ymm2, ymm1
140004d61  vpmovmskb r11d, ymm2
140004d65  shl r11, 0x20
140004d69  or r11, r10
140004d6c  mov qword ptr [r8 + 8*rdx + 0x10], r11
140004d71  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140004d76  vpcmpeqb ymm3, ymm2, ymm0
140004d7a  vpmovmskb r10d, ymm3
140004d7e  vpcmpeqb ymm2, ymm2, ymm1
140004d82  vpmovmskb r11d, ymm2
140004d86  shl r11, 0x20
140004d8a  or r11, r10
140004d8d  mov qword ptr [r8 + 8*rdx + 0x18], r11
140004d92  vmovdqu ymm2, ymmword ptr [rcx + 0x80]
140004d9a  vpcmpeqb ymm3, ymm2, ymm0
140004d9e  vpmovmskb r10d, ymm3
140004da2  vpcmpeqb ymm2, ymm2, ymm1
140004da6  vpmovmskb r11d, ymm2
140004daa  shl r11, 0x20
140004dae  or r11, r10
140004db1  mov qword ptr [r8 + 8*rdx + 0x20], r11
140004db6  vmovdqu ymm2, ymmword ptr [rcx + 0xa0]
140004dbe  vpcmpeqb ymm3, ymm2, ymm0
140004dc2  vpmovmskb r10d, ymm3
140004dc6  vpcmpeqb ymm2, ymm2, ymm1
140004dca  vpmovmskb r11d, ymm2
140004dce  shl r11, 0x20
140004dd2  or r11, r10
140004dd5  mov qword ptr [r8 + 8*rdx + 0x28], r11
140004dda  vmovdqu ymm2, ymmword ptr [rcx + 0xc0]
140004de2  vpcmpeqb ymm3, ymm2, ymm0
140004de6  vpmovmskb r10d, ymm3
140004dea  vpcmpeqb ymm2, ymm2, ymm1
140004dee  vpmovmskb r11d, ymm2
140004df2  shl r11, 0x20
140004df6  or r11, r10
140004df9  mov qword ptr [r8 + 8*rdx + 0x30], r11
140004dfe  vmovdqu ymm2, ymmword ptr [rcx + 0xe0]
140004e06  add rcx, 0x100
140004e0d  vpcmpeqb ymm3, ymm2, ymm0
140004e11  vpmovmskb r10d, ymm3
140004e15  vpcmpeqb ymm2, ymm2, ymm1
140004e19  vpmovmskb r11d, ymm2
140004e1d  shl r11, 0x20
140004e21  or r11, r10
140004e24  mov qword ptr [r8 + 8*rdx + 0x38], r11
140004e29  add rdx, 0x8
140004e2d  cmp r9, rdx
140004e30  jne 0x140004d10 <.text+0x3d10>
140004e36  test rax, rax
140004e39  je 0x140004e8a <.text+0x3e8a>
140004e3b  lea rdx, [r8 + 8*rdx]
140004e3f  shl eax, 0x3
140004e42  xor r8d, r8d
140004e45  vpbroadcastd ymm0, dword ptr [rip + 0x1f5be] # 0x14002440c
140004e4e  vpbroadcastd ymm1, dword ptr [rip + 0x1f5b1] # 0x140024408
140004e57  nop word ptr [rax + rax]
140004e60  vmovdqu ymm2, ymmword ptr [rcx + 4*r8]
140004e66  vpcmpeqb ymm3, ymm2, ymm0
140004e6a  vpmovmskb r9d, ymm3
140004e6e  vpcmpeqb ymm2, ymm2, ymm1
140004e72  vpmovmskb r10d, ymm2
140004e76  shl r10, 0x20
140004e7a  or r10, r9
140004e7d  mov qword ptr [rdx + r8], r10
140004e81  add r8, 0x8
140004e85  cmp rax, r8
140004e88  jne 0x140004e60 <.text+0x3e60>
140004e8a  xor eax, eax
140004e8c  vzeroupper
140004e8f  ret
