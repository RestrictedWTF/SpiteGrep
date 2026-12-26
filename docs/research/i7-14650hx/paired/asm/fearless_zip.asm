140005650  push rsi
140005651  sub rsp, 0x20
140005655  movsxd rax, edx
140005658  mov r8, rax
14000565b  inc r8
14000565e  je 0x1400057b3 <.text+0x47b3>
140005664  shr rax, 0x5
140005668  shr r8, 0x5
14000566c  cmp r8, rax
14000566f  cmovae r8, rax
140005673  test r8, r8
140005676  je 0x14000568e <.text+0x468e>
140005678  mov edx, r8d
14000567b  and edx, 0x3
14000567e  cmp r8, 0x4
140005682  jae 0x140005696 <.text+0x4696>
140005684  xor eax, eax
140005686  xor r9d, r9d
140005689  jmp 0x140005753 <.text+0x4753>
14000568e  xor eax, eax
140005690  add rsp, 0x20
140005694  pop rsi
140005695  ret
140005696  and r8, -0x4
14000569a  lea r10, [rcx + 0x61]
14000569e  xor eax, eax
1400056a0  vpbroadcastd ymm0, dword ptr [rip + 0x1ee17] # 0x1400244c0
1400056a9  vpbroadcastd ymm1, dword ptr [rip + 0x1ee12] # 0x1400244c4
1400056b2  vpbroadcastd ymm2, dword ptr [rip + 0x1ee0d] # 0x1400244c8
1400056bb  xor r9d, r9d
1400056be  nop
1400056c0  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x61]
1400056c6  vpand ymm4, ymm1, ymmword ptr [r10 - 0x60]
1400056cc  vpcmpeqb ymm4, ymm4, ymm2
1400056d0  vpand ymm3, ymm3, ymm4
1400056d4  vpmovmskb r11d, ymm3
1400056d8  popcnt r11d, r11d
1400056dd  add rax, r11
1400056e0  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x41]
1400056e6  vpand ymm4, ymm1, ymmword ptr [r10 - 0x40]
1400056ec  vpcmpeqb ymm4, ymm4, ymm2
1400056f0  vpand ymm3, ymm3, ymm4
1400056f4  vpmovmskb r11d, ymm3
1400056f8  popcnt r11d, r11d
1400056fd  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x21]
140005703  vpand ymm4, ymm1, ymmword ptr [r10 - 0x20]
140005709  vpcmpeqb ymm4, ymm4, ymm2
14000570d  vpand ymm3, ymm3, ymm4
140005711  vpmovmskb esi, ymm3
140005715  popcnt esi, esi
140005719  add rsi, r11
14000571c  add rsi, rax
14000571f  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x1]
140005725  vpand ymm4, ymm1, ymmword ptr [r10]
14000572a  add r9, 0x4
14000572e  vpcmpeqb ymm4, ymm4, ymm2
140005732  vpand ymm3, ymm3, ymm4
140005736  vpmovmskb eax, ymm3
14000573a  popcnt eax, eax
14000573e  add rax, rsi
140005741  sub r10, -0x80
140005745  cmp r8, r9
140005748  jne 0x1400056c0 <.text+0x46c0>
14000574e  test rdx, rdx
140005751  je 0x1400057aa <.text+0x47aa>
140005753  shl r9, 0x5
140005757  add rcx, r9
14000575a  inc rcx
14000575d  shl edx, 0x5
140005760  xor r8d, r8d
140005763  vpbroadcastd ymm0, dword ptr [rip + 0x1ed54] # 0x1400244c0
14000576c  vpbroadcastd ymm1, dword ptr [rip + 0x1ed4f] # 0x1400244c4
140005775  vpbroadcastd ymm2, dword ptr [rip + 0x1ed4a] # 0x1400244c8
14000577e  nop
140005780  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + r8 - 0x1]
140005787  vpand ymm4, ymm1, ymmword ptr [rcx + r8]
14000578d  vpcmpeqb ymm4, ymm4, ymm2
140005791  vpand ymm3, ymm3, ymm4
140005795  vpmovmskb r9d, ymm3
140005799  popcnt r9d, r9d
14000579e  add rax, r9
1400057a1  add r8, 0x20
1400057a5  cmp rdx, r8
1400057a8  jne 0x140005780 <.text+0x4780>
1400057aa  add rsp, 0x20
1400057ae  pop rsi
1400057af  vzeroupper
1400057b2  ret
1400057b3  lea r9, [rip + 0x1f126] # 0x1400248e0
1400057ba  mov ecx, 0x1
1400057bf  xor edx, edx
1400057c1  xor r8d, r8d
1400057c4  call 0x140023c40 <.text+0x22c40>
1400057c9  ud2
