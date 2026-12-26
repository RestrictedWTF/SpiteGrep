140005010  cmp edx, 0x20
140005013  jae 0x140005018 <.text+0x4018>
140005015  xor eax, eax
140005017  ret
140005018  movsxd rax, edx
14000501b  add rax, -0x20
14000501f  mov r8, rax
140005022  shr r8, 0x5
140005026  inc r8
140005029  mov edx, r8d
14000502c  and edx, 0x7
14000502f  cmp rax, 0xe0
140005035  jae 0x14000503e <.text+0x403e>
140005037  xor eax, eax
140005039  jmp 0x1400050fd <.text+0x40fd>
14000503e  and r8, -0x8
140005042  xor eax, eax
140005044  vpbroadcastd ymm0, dword ptr [rip + 0x1f3bf] # 0x14002440c
14000504d  nop dword ptr [rax]
140005050  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx]
140005054  vpmovmskb r9d, ymm1
140005058  popcnt r9d, r9d
14000505d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x20]
140005062  add rax, r9
140005065  vpmovmskb r9d, ymm1
140005069  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x40]
14000506e  popcnt r9d, r9d
140005073  vpmovmskb r10d, ymm1
140005077  popcnt r10d, r10d
14000507c  add r10, r9
14000507f  add r10, rax
140005082  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x60]
140005087  vpmovmskb eax, ymm1
14000508b  popcnt eax, eax
14000508f  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x80]
140005097  vpmovmskb r9d, ymm1
14000509b  popcnt r9d, r9d
1400050a0  add r9, rax
1400050a3  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xa0]
1400050ab  vpmovmskb eax, ymm1
1400050af  xor r11d, r11d
1400050b2  popcnt r11d, eax
1400050b7  add r11, r9
1400050ba  add r11, r10
1400050bd  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xc0]
1400050c5  vpmovmskb eax, ymm1
1400050c9  xor r9d, r9d
1400050cc  popcnt r9d, eax
1400050d1  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xe0]
1400050d9  add rcx, 0x100
1400050e0  vpmovmskb eax, ymm1
1400050e4  popcnt eax, eax
1400050e8  add rax, r9
1400050eb  add rax, r11
1400050ee  add r8, -0x8
1400050f2  jne 0x140005050 <.text+0x4050>
1400050f8  test rdx, rdx
1400050fb  je 0x14000512b <.text+0x412b>
1400050fd  shl edx, 0x5
140005100  xor r8d, r8d
140005103  vpbroadcastd ymm0, dword ptr [rip + 0x1f300] # 0x14002440c
14000510c  nop dword ptr [rax]
140005110  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140005116  vpmovmskb r9d, ymm1
14000511a  popcnt r9d, r9d
14000511f  add rax, r9
140005122  add r8, 0x20
140005126  cmp rdx, r8
140005129  jne 0x140005110 <.text+0x4110>
14000512b  vzeroupper
14000512e  ret
