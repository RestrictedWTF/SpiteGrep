140005660  cmp edx, 0x20
140005663  jae 0x140005668 <.text+0x4668>
140005665  xor eax, eax
140005667  ret
140005668  movsxd rax, edx
14000566b  add rax, -0x20
14000566f  mov r8, rax
140005672  shr r8, 0x5
140005676  inc r8
140005679  mov edx, r8d
14000567c  and edx, 0x7
14000567f  cmp rax, 0xe0
140005685  jae 0x14000568e <.text+0x468e>
140005687  xor eax, eax
140005689  jmp 0x14000574d <.text+0x474d>
14000568e  and r8, -0x8
140005692  xor eax, eax
140005694  vpbroadcastd ymm0, dword ptr [rip + 0x1ed6f] # 0x14002440c
14000569d  nop dword ptr [rax]
1400056a0  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx]
1400056a4  vpmovmskb r9d, ymm1
1400056a8  popcnt r9d, r9d
1400056ad  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x20]
1400056b2  add rax, r9
1400056b5  vpmovmskb r9d, ymm1
1400056b9  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x40]
1400056be  popcnt r9d, r9d
1400056c3  vpmovmskb r10d, ymm1
1400056c7  popcnt r10d, r10d
1400056cc  add r10, r9
1400056cf  add r10, rax
1400056d2  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x60]
1400056d7  vpmovmskb eax, ymm1
1400056db  popcnt eax, eax
1400056df  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x80]
1400056e7  vpmovmskb r9d, ymm1
1400056eb  popcnt r9d, r9d
1400056f0  add r9, rax
1400056f3  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xa0]
1400056fb  vpmovmskb eax, ymm1
1400056ff  xor r11d, r11d
140005702  popcnt r11d, eax
140005707  add r11, r9
14000570a  add r11, r10
14000570d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xc0]
140005715  vpmovmskb eax, ymm1
140005719  xor r9d, r9d
14000571c  popcnt r9d, eax
140005721  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xe0]
140005729  add rcx, 0x100
140005730  vpmovmskb eax, ymm1
140005734  popcnt eax, eax
140005738  add rax, r9
14000573b  add rax, r11
14000573e  add r8, -0x8
140005742  jne 0x1400056a0 <.text+0x46a0>
140005748  test rdx, rdx
14000574b  je 0x14000577b <.text+0x477b>
14000574d  shl edx, 0x5
140005750  xor r8d, r8d
140005753  vpbroadcastd ymm0, dword ptr [rip + 0x1ecb0] # 0x14002440c
14000575c  nop dword ptr [rax]
140005760  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140005766  vpmovmskb r9d, ymm1
14000576a  popcnt r9d, r9d
14000576f  add rax, r9
140005772  add r8, 0x20
140005776  cmp rdx, r8
140005779  jne 0x140005760 <.text+0x4760>
14000577b  vzeroupper
14000577e  ret
