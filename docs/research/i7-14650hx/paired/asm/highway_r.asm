140006370  push rsi
140006371  test edx, edx
140006373  jle 0x14000639a <.text+0x539a>
140006375  mov r9d, edx
140006378  dec r9
14000637b  shr r9, 0x5
14000637f  inc r9
140006382  mov r8d, r9d
140006385  and r8d, 0x7
140006389  cmp edx, 0xe1
14000638f  jae 0x14000639e <.text+0x539e>
140006391  xor edx, edx
140006393  xor eax, eax
140006395  jmp 0x140006463 <.text+0x5463>
14000639a  xor eax, eax
14000639c  pop rsi
14000639d  ret
14000639e  and r9, -0x8
1400063a2  xor edx, edx
1400063a4  vpbroadcastd ymm0, dword ptr [rip + 0x1e05f] # 0x14002440c
1400063ad  xor eax, eax
1400063af  nop
1400063b0  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx]
1400063b5  vpmovmskb r10d, ymm1
1400063b9  popcnt r10d, r10d
1400063be  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x20]
1400063c4  add rax, r10
1400063c7  vpmovmskb r10d, ymm1
1400063cb  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x40]
1400063d1  popcnt r10d, r10d
1400063d6  vpmovmskb r11d, ymm1
1400063da  popcnt r11d, r11d
1400063df  add r11, r10
1400063e2  add r11, rax
1400063e5  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x60]
1400063eb  vpmovmskb eax, ymm1
1400063ef  popcnt eax, eax
1400063f3  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x80]
1400063fc  vpmovmskb r10d, ymm1
140006400  popcnt r10d, r10d
140006405  add r10, rax
140006408  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xa0]
140006411  vpmovmskb eax, ymm1
140006415  xor esi, esi
140006417  popcnt esi, eax
14000641b  add rsi, r10
14000641e  add rsi, r11
140006421  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xc0]
14000642a  vpmovmskb eax, ymm1
14000642e  xor r10d, r10d
140006431  popcnt r10d, eax
140006436  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xe0]
14000643f  vpmovmskb eax, ymm1
140006443  popcnt eax, eax
140006447  add rax, r10
14000644a  add rax, rsi
14000644d  add rdx, 0x100
140006454  add r9, -0x8
140006458  jne 0x1400063b0 <.text+0x53b0>
14000645e  test r8, r8
140006461  je 0x14000649a <.text+0x549a>
140006463  add rcx, rdx
140006466  shl r8d, 0x5
14000646a  xor edx, edx
14000646c  vpbroadcastd ymm0, dword ptr [rip + 0x1df97] # 0x14002440c
140006475  nop word ptr cs:[rax + rax]
140006480  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx]
140006485  vpmovmskb r9d, ymm1
140006489  popcnt r9d, r9d
14000648e  add rax, r9
140006491  add rdx, 0x20
140006495  cmp r8, rdx
140006498  jne 0x140006480 <.text+0x5480>
14000649a  pop rsi
14000649b  vzeroupper
14000649e  ret
14000649f  nop
