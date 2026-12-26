140005530  cmp edx, 0x20
140005533  jae 0x140005538 <.text+0x4538>
140005535  xor eax, eax
140005537  ret
140005538  movsxd rax, edx
14000553b  add rax, -0x20
14000553f  mov r8, rax
140005542  shr r8, 0x5
140005546  inc r8
140005549  mov edx, r8d
14000554c  and edx, 0x7
14000554f  cmp rax, 0xe0
140005555  jae 0x14000555e <.text+0x455e>
140005557  xor eax, eax
140005559  jmp 0x14000561d <.text+0x461d>
14000555e  and r8, -0x8
140005562  xor eax, eax
140005564  vpbroadcastd ymm0, dword ptr [rip + 0x1ee9f] # 0x14002440c
14000556d  nop dword ptr [rax]
140005570  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx]
140005574  vpmovmskb r9d, ymm1
140005578  popcnt r9d, r9d
14000557d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x20]
140005582  add rax, r9
140005585  vpmovmskb r9d, ymm1
140005589  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x40]
14000558e  popcnt r9d, r9d
140005593  vpmovmskb r10d, ymm1
140005597  popcnt r10d, r10d
14000559c  add r10, r9
14000559f  add r10, rax
1400055a2  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x60]
1400055a7  vpmovmskb eax, ymm1
1400055ab  popcnt eax, eax
1400055af  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x80]
1400055b7  vpmovmskb r9d, ymm1
1400055bb  popcnt r9d, r9d
1400055c0  add r9, rax
1400055c3  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xa0]
1400055cb  vpmovmskb eax, ymm1
1400055cf  xor r11d, r11d
1400055d2  popcnt r11d, eax
1400055d7  add r11, r9
1400055da  add r11, r10
1400055dd  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xc0]
1400055e5  vpmovmskb eax, ymm1
1400055e9  xor r9d, r9d
1400055ec  popcnt r9d, eax
1400055f1  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xe0]
1400055f9  add rcx, 0x100
140005600  vpmovmskb eax, ymm1
140005604  popcnt eax, eax
140005608  add rax, r9
14000560b  add rax, r11
14000560e  add r8, -0x8
140005612  jne 0x140005570 <.text+0x4570>
140005618  test rdx, rdx
14000561b  je 0x14000564b <.text+0x464b>
14000561d  shl edx, 0x5
140005620  xor r8d, r8d
140005623  vpbroadcastd ymm0, dword ptr [rip + 0x1ede0] # 0x14002440c
14000562c  nop dword ptr [rax]
140005630  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140005636  vpmovmskb r9d, ymm1
14000563a  popcnt r9d, r9d
14000563f  add rax, r9
140005642  add r8, 0x20
140005646  cmp rdx, r8
140005649  jne 0x140005630 <.text+0x4630>
14000564b  vzeroupper
14000564e  ret
