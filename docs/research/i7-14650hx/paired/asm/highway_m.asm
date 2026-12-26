140006760  push rsi
140006761  test edx, edx
140006763  jle 0x140006899 <.text+0x5899>
140006769  mov r9d, edx
14000676c  dec r9
14000676f  shr r9, 0x5
140006773  inc r9
140006776  mov eax, r9d
140006779  and eax, 0x3
14000677c  cmp edx, 0x61
14000677f  jae 0x140006788 <.text+0x5788>
140006781  xor edx, edx
140006783  jmp 0x14000684c <.text+0x584c>
140006788  shl r9, 0x3
14000678c  and r9, -0x20
140006790  xor edx, edx
140006792  vpbroadcastd ymm0, dword ptr [rip + 0x1dc71] # 0x14002440c
14000679b  vpbroadcastd ymm1, dword ptr [rip + 0x1dc64] # 0x140024408
1400067a4  xor r10d, r10d
1400067a7  nop word ptr [rax + rax]
1400067b0  vmovdqu ymm2, ymmword ptr [rcx + rdx]
1400067b5  vpcmpeqb ymm3, ymm2, ymm0
1400067b9  vpmovmskb r11d, ymm3
1400067bd  vpcmpeqb ymm2, ymm2, ymm1
1400067c1  vpmovmskb esi, ymm2
1400067c5  shl rsi, 0x20
1400067c9  or rsi, r11
1400067cc  mov qword ptr [r8 + r10], rsi
1400067d0  vmovdqu ymm2, ymmword ptr [rcx + rdx + 0x20]
1400067d6  vpcmpeqb ymm3, ymm2, ymm0
1400067da  vpmovmskb r11d, ymm3
1400067de  vpcmpeqb ymm2, ymm2, ymm1
1400067e2  vpmovmskb esi, ymm2
1400067e6  shl rsi, 0x20
1400067ea  or rsi, r11
1400067ed  mov qword ptr [r8 + r10 + 0x8], rsi
1400067f2  vmovdqu ymm2, ymmword ptr [rcx + rdx + 0x40]
1400067f8  vpcmpeqb ymm3, ymm2, ymm0
1400067fc  vpmovmskb r11d, ymm3
140006800  vpcmpeqb ymm2, ymm2, ymm1
140006804  vpmovmskb esi, ymm2
140006808  shl rsi, 0x20
14000680c  or rsi, r11
14000680f  mov qword ptr [r8 + r10 + 0x10], rsi
140006814  vmovdqu ymm2, ymmword ptr [rcx + rdx + 0x60]
14000681a  vpcmpeqb ymm3, ymm2, ymm0
14000681e  vpmovmskb r11d, ymm3
140006822  vpcmpeqb ymm2, ymm2, ymm1
140006826  vpmovmskb esi, ymm2
14000682a  shl rsi, 0x20
14000682e  or rsi, r11
140006831  mov qword ptr [r8 + r10 + 0x18], rsi
140006836  sub rdx, -0x80
14000683a  add r10, 0x20
14000683e  cmp r9, r10
140006841  jne 0x1400067b0 <.text+0x57b0>
140006847  test rax, rax
14000684a  je 0x140006899 <.text+0x5899>
14000684c  add rcx, rdx
14000684f  shr rdx, 0x2
140006853  add r8, rdx
140006856  shl eax, 0x3
140006859  xor edx, edx
14000685b  vpbroadcastd ymm0, dword ptr [rip + 0x1dba8] # 0x14002440c
140006864  vpbroadcastd ymm1, dword ptr [rip + 0x1db9b] # 0x140024408
14000686d  nop dword ptr [rax]
140006870  vmovdqu ymm2, ymmword ptr [rcx + 4*rdx]
140006875  vpcmpeqb ymm3, ymm2, ymm0
140006879  vpmovmskb r9d, ymm3
14000687d  vpcmpeqb ymm2, ymm2, ymm1
140006881  vpmovmskb r10d, ymm2
140006885  shl r10, 0x20
140006889  or r10, r9
14000688c  mov qword ptr [r8 + rdx], r10
140006890  add rdx, 0x8
140006894  cmp rax, rdx
140006897  jne 0x140006870 <.text+0x5870>
140006899  xor eax, eax
14000689b  pop rsi
14000689c  vzeroupper
14000689f  ret
