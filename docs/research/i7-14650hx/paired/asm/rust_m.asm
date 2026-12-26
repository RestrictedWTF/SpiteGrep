1400059b0  cmp edx, 0x20
1400059b3  jb 0x140005b7a <.text+0x4b7a>
1400059b9  movsxd rdx, edx
1400059bc  add rdx, -0x20
1400059c0  mov r9, rdx
1400059c3  shr r9, 0x5
1400059c7  inc r9
1400059ca  mov eax, r9d
1400059cd  and eax, 0x7
1400059d0  cmp rdx, 0xe0
1400059d7  jae 0x1400059e0 <.text+0x49e0>
1400059d9  xor edx, edx
1400059db  jmp 0x140005b2b <.text+0x4b2b>
1400059e0  and r9, -0x8
1400059e4  xor edx, edx
1400059e6  vpbroadcastd ymm0, dword ptr [rip + 0x1ea1d] # 0x14002440c
1400059ef  vpbroadcastd ymm1, dword ptr [rip + 0x1ea10] # 0x140024408
1400059f8  nop dword ptr [rax + rax]
140005a00  vmovdqu ymm2, ymmword ptr [rcx]
140005a04  vpcmpeqb ymm3, ymm2, ymm0
140005a08  vpmovmskb r10d, ymm3
140005a0c  vpcmpeqb ymm2, ymm2, ymm1
140005a10  vpmovmskb r11d, ymm2
140005a14  shl r11, 0x20
140005a18  or r11, r10
140005a1b  mov qword ptr [r8 + 8*rdx], r11
140005a1f  vmovdqu ymm2, ymmword ptr [rcx + 0x20]
140005a24  vpcmpeqb ymm3, ymm2, ymm0
140005a28  vpmovmskb r10d, ymm3
140005a2c  vpcmpeqb ymm2, ymm2, ymm1
140005a30  vpmovmskb r11d, ymm2
140005a34  shl r11, 0x20
140005a38  or r11, r10
140005a3b  mov qword ptr [r8 + 8*rdx + 0x8], r11
140005a40  vmovdqu ymm2, ymmword ptr [rcx + 0x40]
140005a45  vpcmpeqb ymm3, ymm2, ymm0
140005a49  vpmovmskb r10d, ymm3
140005a4d  vpcmpeqb ymm2, ymm2, ymm1
140005a51  vpmovmskb r11d, ymm2
140005a55  shl r11, 0x20
140005a59  or r11, r10
140005a5c  mov qword ptr [r8 + 8*rdx + 0x10], r11
140005a61  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140005a66  vpcmpeqb ymm3, ymm2, ymm0
140005a6a  vpmovmskb r10d, ymm3
140005a6e  vpcmpeqb ymm2, ymm2, ymm1
140005a72  vpmovmskb r11d, ymm2
140005a76  shl r11, 0x20
140005a7a  or r11, r10
140005a7d  mov qword ptr [r8 + 8*rdx + 0x18], r11
140005a82  vmovdqu ymm2, ymmword ptr [rcx + 0x80]
140005a8a  vpcmpeqb ymm3, ymm2, ymm0
140005a8e  vpmovmskb r10d, ymm3
140005a92  vpcmpeqb ymm2, ymm2, ymm1
140005a96  vpmovmskb r11d, ymm2
140005a9a  shl r11, 0x20
140005a9e  or r11, r10
140005aa1  mov qword ptr [r8 + 8*rdx + 0x20], r11
140005aa6  vmovdqu ymm2, ymmword ptr [rcx + 0xa0]
140005aae  vpcmpeqb ymm3, ymm2, ymm0
140005ab2  vpmovmskb r10d, ymm3
140005ab6  vpcmpeqb ymm2, ymm2, ymm1
140005aba  vpmovmskb r11d, ymm2
140005abe  shl r11, 0x20
140005ac2  or r11, r10
140005ac5  mov qword ptr [r8 + 8*rdx + 0x28], r11
140005aca  vmovdqu ymm2, ymmword ptr [rcx + 0xc0]
140005ad2  vpcmpeqb ymm3, ymm2, ymm0
140005ad6  vpmovmskb r10d, ymm3
140005ada  vpcmpeqb ymm2, ymm2, ymm1
140005ade  vpmovmskb r11d, ymm2
140005ae2  shl r11, 0x20
140005ae6  or r11, r10
140005ae9  mov qword ptr [r8 + 8*rdx + 0x30], r11
140005aee  vmovdqu ymm2, ymmword ptr [rcx + 0xe0]
140005af6  add rcx, 0x100
140005afd  vpcmpeqb ymm3, ymm2, ymm0
140005b01  vpmovmskb r10d, ymm3
140005b05  vpcmpeqb ymm2, ymm2, ymm1
140005b09  vpmovmskb r11d, ymm2
140005b0d  shl r11, 0x20
140005b11  or r11, r10
140005b14  mov qword ptr [r8 + 8*rdx + 0x38], r11
140005b19  add rdx, 0x8
140005b1d  cmp r9, rdx
140005b20  jne 0x140005a00 <.text+0x4a00>
140005b26  test rax, rax
140005b29  je 0x140005b7a <.text+0x4b7a>
140005b2b  lea rdx, [r8 + 8*rdx]
140005b2f  shl eax, 0x3
140005b32  xor r8d, r8d
140005b35  vpbroadcastd ymm0, dword ptr [rip + 0x1e8ce] # 0x14002440c
140005b3e  vpbroadcastd ymm1, dword ptr [rip + 0x1e8c1] # 0x140024408
140005b47  nop word ptr [rax + rax]
140005b50  vmovdqu ymm2, ymmword ptr [rcx + 4*r8]
140005b56  vpcmpeqb ymm3, ymm2, ymm0
140005b5a  vpmovmskb r9d, ymm3
140005b5e  vpcmpeqb ymm2, ymm2, ymm1
140005b62  vpmovmskb r10d, ymm2
140005b66  shl r10, 0x20
140005b6a  or r10, r9
140005b6d  mov qword ptr [rdx + r8], r10
140005b71  add r8, 0x8
140005b75  cmp rax, r8
140005b78  jne 0x140005b50 <.text+0x4b50>
140005b7a  xor eax, eax
140005b7c  vzeroupper
140005b7f  ret
