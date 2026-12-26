140005f40  push rsi
140005f41  test edx, edx
140005f43  jle 0x140006079 <.text+0x5079>
140005f49  mov r9d, edx
140005f4c  dec r9
140005f4f  shr r9, 0x5
140005f53  inc r9
140005f56  mov eax, r9d
140005f59  and eax, 0x3
140005f5c  cmp edx, 0x61
140005f5f  jae 0x140005f68 <.text+0x4f68>
140005f61  xor edx, edx
140005f63  jmp 0x14000602c <.text+0x502c>
140005f68  shl r9, 0x3
140005f6c  and r9, -0x20
140005f70  xor edx, edx
140005f72  vpbroadcastd ymm0, dword ptr [rip + 0x1e491] # 0x14002440c
140005f7b  vpbroadcastd ymm1, dword ptr [rip + 0x1e484] # 0x140024408
140005f84  xor r10d, r10d
140005f87  nop word ptr [rax + rax]
140005f90  vmovdqu ymm2, ymmword ptr [rcx + rdx]
140005f95  vpcmpeqb ymm3, ymm2, ymm0
140005f99  vpmovmskb r11d, ymm3
140005f9d  vpcmpeqb ymm2, ymm2, ymm1
140005fa1  vpmovmskb esi, ymm2
140005fa5  shl rsi, 0x20
140005fa9  or rsi, r11
140005fac  mov qword ptr [r8 + r10], rsi
140005fb0  vmovdqu ymm2, ymmword ptr [rcx + rdx + 0x20]
140005fb6  vpcmpeqb ymm3, ymm2, ymm0
140005fba  vpmovmskb r11d, ymm3
140005fbe  vpcmpeqb ymm2, ymm2, ymm1
140005fc2  vpmovmskb esi, ymm2
140005fc6  shl rsi, 0x20
140005fca  or rsi, r11
140005fcd  mov qword ptr [r8 + r10 + 0x8], rsi
140005fd2  vmovdqu ymm2, ymmword ptr [rcx + rdx + 0x40]
140005fd8  vpcmpeqb ymm3, ymm2, ymm0
140005fdc  vpmovmskb r11d, ymm3
140005fe0  vpcmpeqb ymm2, ymm2, ymm1
140005fe4  vpmovmskb esi, ymm2
140005fe8  shl rsi, 0x20
140005fec  or rsi, r11
140005fef  mov qword ptr [r8 + r10 + 0x10], rsi
140005ff4  vmovdqu ymm2, ymmword ptr [rcx + rdx + 0x60]
140005ffa  vpcmpeqb ymm3, ymm2, ymm0
140005ffe  vpmovmskb r11d, ymm3
140006002  vpcmpeqb ymm2, ymm2, ymm1
140006006  vpmovmskb esi, ymm2
14000600a  shl rsi, 0x20
14000600e  or rsi, r11
140006011  mov qword ptr [r8 + r10 + 0x18], rsi
140006016  sub rdx, -0x80
14000601a  add r10, 0x20
14000601e  cmp r9, r10
140006021  jne 0x140005f90 <.text+0x4f90>
140006027  test rax, rax
14000602a  je 0x140006079 <.text+0x5079>
14000602c  add rcx, rdx
14000602f  shr rdx, 0x2
140006033  add r8, rdx
140006036  shl eax, 0x3
140006039  xor edx, edx
14000603b  vpbroadcastd ymm0, dword ptr [rip + 0x1e3c8] # 0x14002440c
140006044  vpbroadcastd ymm1, dword ptr [rip + 0x1e3bb] # 0x140024408
14000604d  nop dword ptr [rax]
140006050  vmovdqu ymm2, ymmword ptr [rcx + 4*rdx]
140006055  vpcmpeqb ymm3, ymm2, ymm0
140006059  vpmovmskb r9d, ymm3
14000605d  vpcmpeqb ymm2, ymm2, ymm1
140006061  vpmovmskb r10d, ymm2
140006065  shl r10, 0x20
140006069  or r10, r9
14000606c  mov qword ptr [r8 + rdx], r10
140006070  add rdx, 0x8
140006074  cmp rax, rdx
140006077  jne 0x140006050 <.text+0x5050>
140006079  xor eax, eax
14000607b  pop rsi
14000607c  vzeroupper
14000607f  ret
