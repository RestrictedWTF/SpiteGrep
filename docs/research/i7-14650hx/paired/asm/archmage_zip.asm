140004a10  push rsi
140004a11  sub rsp, 0x20
140004a15  movsxd rax, edx
140004a18  mov r8, rax
140004a1b  inc r8
140004a1e  je 0x140004b73 <.text+0x3b73>
140004a24  shr rax, 0x5
140004a28  shr r8, 0x5
140004a2c  cmp r8, rax
140004a2f  cmovae r8, rax
140004a33  test r8, r8
140004a36  je 0x140004a4e <.text+0x3a4e>
140004a38  mov edx, r8d
140004a3b  and edx, 0x3
140004a3e  cmp r8, 0x4
140004a42  jae 0x140004a56 <.text+0x3a56>
140004a44  xor eax, eax
140004a46  xor r9d, r9d
140004a49  jmp 0x140004b13 <.text+0x3b13>
140004a4e  xor eax, eax
140004a50  add rsp, 0x20
140004a54  pop rsi
140004a55  ret
140004a56  and r8, -0x4
140004a5a  lea r10, [rcx + 0x61]
140004a5e  xor eax, eax
140004a60  vpbroadcastd ymm0, dword ptr [rip + 0x1fa57] # 0x1400244c0
140004a69  vpbroadcastd ymm1, dword ptr [rip + 0x1fa52] # 0x1400244c4
140004a72  vpbroadcastd ymm2, dword ptr [rip + 0x1fa4d] # 0x1400244c8
140004a7b  xor r9d, r9d
140004a7e  nop
140004a80  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x61]
140004a86  vpand ymm4, ymm1, ymmword ptr [r10 - 0x60]
140004a8c  vpcmpeqb ymm4, ymm4, ymm2
140004a90  vpand ymm3, ymm3, ymm4
140004a94  vpmovmskb r11d, ymm3
140004a98  popcnt r11d, r11d
140004a9d  add rax, r11
140004aa0  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x41]
140004aa6  vpand ymm4, ymm1, ymmword ptr [r10 - 0x40]
140004aac  vpcmpeqb ymm4, ymm4, ymm2
140004ab0  vpand ymm3, ymm3, ymm4
140004ab4  vpmovmskb r11d, ymm3
140004ab8  popcnt r11d, r11d
140004abd  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x21]
140004ac3  vpand ymm4, ymm1, ymmword ptr [r10 - 0x20]
140004ac9  vpcmpeqb ymm4, ymm4, ymm2
140004acd  vpand ymm3, ymm3, ymm4
140004ad1  vpmovmskb esi, ymm3
140004ad5  popcnt esi, esi
140004ad9  add rsi, r11
140004adc  add rsi, rax
140004adf  vpcmpeqb ymm3, ymm0, ymmword ptr [r10 - 0x1]
140004ae5  vpand ymm4, ymm1, ymmword ptr [r10]
140004aea  add r9, 0x4
140004aee  vpcmpeqb ymm4, ymm4, ymm2
140004af2  vpand ymm3, ymm3, ymm4
140004af6  vpmovmskb eax, ymm3
140004afa  popcnt eax, eax
140004afe  add rax, rsi
140004b01  sub r10, -0x80
140004b05  cmp r8, r9
140004b08  jne 0x140004a80 <.text+0x3a80>
140004b0e  test rdx, rdx
140004b11  je 0x140004b6a <.text+0x3b6a>
140004b13  shl r9, 0x5
140004b17  add rcx, r9
140004b1a  inc rcx
140004b1d  shl edx, 0x5
140004b20  xor r8d, r8d
140004b23  vpbroadcastd ymm0, dword ptr [rip + 0x1f994] # 0x1400244c0
140004b2c  vpbroadcastd ymm1, dword ptr [rip + 0x1f98f] # 0x1400244c4
140004b35  vpbroadcastd ymm2, dword ptr [rip + 0x1f98a] # 0x1400244c8
140004b3e  nop
140004b40  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + r8 - 0x1]
140004b47  vpand ymm4, ymm1, ymmword ptr [rcx + r8]
140004b4d  vpcmpeqb ymm4, ymm4, ymm2
140004b51  vpand ymm3, ymm3, ymm4
140004b55  vpmovmskb r9d, ymm3
140004b59  popcnt r9d, r9d
140004b5e  add rax, r9
140004b61  add r8, 0x20
140004b65  cmp rdx, r8
140004b68  jne 0x140004b40 <.text+0x3b40>
140004b6a  add rsp, 0x20
140004b6e  pop rsi
140004b6f  vzeroupper
140004b72  ret
140004b73  lea r9, [rip + 0x1fd4e] # 0x1400248c8
140004b7a  mov ecx, 0x1
140004b7f  xor edx, edx
140004b81  xor r8d, r8d
140004b84  call 0x140023c40 <.text+0x22c40>
140004b89  ud2
