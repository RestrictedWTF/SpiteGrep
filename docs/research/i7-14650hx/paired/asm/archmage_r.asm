1400048f0  cmp edx, 0x20
1400048f3  jae 0x1400048f8 <.text+0x38f8>
1400048f5  xor eax, eax
1400048f7  ret
1400048f8  movsxd rax, edx
1400048fb  add rax, -0x20
1400048ff  mov r8, rax
140004902  shr r8, 0x5
140004906  inc r8
140004909  mov edx, r8d
14000490c  and edx, 0x7
14000490f  cmp rax, 0xe0
140004915  jae 0x14000491e <.text+0x391e>
140004917  xor eax, eax
140004919  jmp 0x1400049dd <.text+0x39dd>
14000491e  and r8, -0x8
140004922  xor eax, eax
140004924  vpbroadcastd ymm0, dword ptr [rip + 0x1fadf] # 0x14002440c
14000492d  nop dword ptr [rax]
140004930  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx]
140004934  vpmovmskb r9d, ymm1
140004938  popcnt r9d, r9d
14000493d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x20]
140004942  add rax, r9
140004945  vpmovmskb r9d, ymm1
140004949  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x40]
14000494e  popcnt r9d, r9d
140004953  vpmovmskb r10d, ymm1
140004957  popcnt r10d, r10d
14000495c  add r10, r9
14000495f  add r10, rax
140004962  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x60]
140004967  vpmovmskb eax, ymm1
14000496b  popcnt eax, eax
14000496f  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x80]
140004977  vpmovmskb r9d, ymm1
14000497b  popcnt r9d, r9d
140004980  add r9, rax
140004983  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xa0]
14000498b  vpmovmskb eax, ymm1
14000498f  xor r11d, r11d
140004992  popcnt r11d, eax
140004997  add r11, r9
14000499a  add r11, r10
14000499d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xc0]
1400049a5  vpmovmskb eax, ymm1
1400049a9  xor r9d, r9d
1400049ac  popcnt r9d, eax
1400049b1  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xe0]
1400049b9  add rcx, 0x100
1400049c0  vpmovmskb eax, ymm1
1400049c4  popcnt eax, eax
1400049c8  add rax, r9
1400049cb  add rax, r11
1400049ce  add r8, -0x8
1400049d2  jne 0x140004930 <.text+0x3930>
1400049d8  test rdx, rdx
1400049db  je 0x140004a0b <.text+0x3a0b>
1400049dd  shl edx, 0x5
1400049e0  xor r8d, r8d
1400049e3  vpbroadcastd ymm0, dword ptr [rip + 0x1fa20] # 0x14002440c
1400049ec  nop dword ptr [rax]
1400049f0  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
1400049f6  vpmovmskb r9d, ymm1
1400049fa  popcnt r9d, r9d
1400049ff  add rax, r9
140004a02  add r8, 0x20
140004a06  cmp rdx, r8
140004a09  jne 0x1400049f0 <.text+0x39f0>
140004a0b  vzeroupper
140004a0e  ret
