140006620  test edx, edx
140006622  jle 0x140006646 <.text+0x5646>
140006624  mov r9d, edx
140006627  dec r9
14000662a  shr r9, 0x5
14000662e  inc r9
140006631  mov r8d, r9d
140006634  and r8d, 0x3
140006638  cmp edx, 0x61
14000663b  jae 0x140006649 <.text+0x5649>
14000663d  xor edx, edx
14000663f  xor eax, eax
140006641  jmp 0x140006701 <.text+0x5701>
140006646  xor eax, eax
140006648  ret
140006649  and r9, -0x4
14000664d  xor edx, edx
14000664f  vpbroadcastd ymm0, dword ptr [rip + 0x1de6c] # 0x1400244c4
140006658  vpbroadcastd ymm1, dword ptr [rip + 0x1de67] # 0x1400244c8
140006661  vpbroadcastd ymm2, dword ptr [rip + 0x1de56] # 0x1400244c0
14000666a  xor eax, eax
14000666c  nop dword ptr [rax]
140006670  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x1]
140006676  vpcmpeqb ymm3, ymm3, ymm1
14000667a  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx]
14000667f  vpand ymm3, ymm4, ymm3
140006683  vpmovmskb r10d, ymm3
140006687  popcnt r10d, r10d
14000668c  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x21]
140006692  add rax, r10
140006695  vpcmpeqb ymm3, ymm3, ymm1
140006699  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx + 0x20]
14000669f  vpand ymm3, ymm4, ymm3
1400066a3  vpmovmskb r10d, ymm3
1400066a7  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x41]
1400066ad  popcnt r10d, r10d
1400066b2  vpcmpeqb ymm3, ymm3, ymm1
1400066b6  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx + 0x40]
1400066bc  vpand ymm3, ymm4, ymm3
1400066c0  vpmovmskb r11d, ymm3
1400066c4  popcnt r11d, r11d
1400066c9  add r11, r10
1400066cc  add r11, rax
1400066cf  vpand ymm3, ymm0, ymmword ptr [rcx + rdx + 0x61]
1400066d5  vpcmpeqb ymm3, ymm3, ymm1
1400066d9  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx + 0x60]
1400066df  vpand ymm3, ymm4, ymm3
1400066e3  vpmovmskb eax, ymm3
1400066e7  popcnt eax, eax
1400066eb  add rax, r11
1400066ee  sub rdx, -0x80
1400066f2  add r9, -0x4
1400066f6  jne 0x140006670 <.text+0x5670>
1400066fc  test r8, r8
1400066ff  je 0x140006758 <.text+0x5758>
140006701  add rcx, rdx
140006704  inc rcx
140006707  shl r8d, 0x5
14000670b  xor edx, edx
14000670d  vpbroadcastd ymm0, dword ptr [rip + 0x1ddae] # 0x1400244c4
140006716  vpbroadcastd ymm1, dword ptr [rip + 0x1dda9] # 0x1400244c8
14000671f  vpbroadcastd ymm2, dword ptr [rip + 0x1dd98] # 0x1400244c0
140006728  nop dword ptr [rax + rax]
140006730  vpand ymm3, ymm0, ymmword ptr [rcx + rdx]
140006735  vpcmpeqb ymm3, ymm3, ymm1
140006739  vpcmpeqb ymm4, ymm2, ymmword ptr [rcx + rdx - 0x1]
14000673f  vpand ymm3, ymm4, ymm3
140006743  vpmovmskb r9d, ymm3
140006747  popcnt r9d, r9d
14000674c  add rax, r9
14000674f  add rdx, 0x20
140006753  cmp r8, rdx
140006756  jne 0x140006730 <.text+0x5730>
140006758  vzeroupper
14000675b  ret
14000675c  nop dword ptr [rax]
