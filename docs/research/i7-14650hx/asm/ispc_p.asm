140008730  push rsi
140008731  test edx, edx
140008733  jle 0x14000874b <.text+0x774b>
140008735  lea r8d, [rdx - 0x1]
140008739  shr r8d, 0x5
14000873d  cmp edx, 0x61
140008740  jae 0x14000874f <.text+0x774f>
140008742  xor edx, edx
140008744  xor eax, eax
140008746  jmp 0x140008811 <.text+0x7811>
14000874b  xor eax, eax
14000874d  pop rsi
14000874e  ret
14000874f  lea r9d, [r8 + 0x1]
140008753  mov r10d, r9d
140008756  and r10d, -0x4
14000875a  xor edx, edx
14000875c  vpbroadcastd ymm0, dword ptr [rip + 0x1bd5b] # 0x1400244c0
140008765  vpbroadcastd ymm1, dword ptr [rip + 0x1bd56] # 0x1400244c4
14000876e  vpbroadcastd ymm2, dword ptr [rip + 0x1bd51] # 0x1400244c8
140008777  xor eax, eax
140008779  nop dword ptr [rax]
140008780  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx]
140008785  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x1]
14000878b  vpcmpeqb ymm4, ymm4, ymm2
14000878f  vpand ymm3, ymm3, ymm4
140008793  vpmovmskb r11d, ymm3
140008797  popcnt r11d, r11d
14000879c  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx + 0x20]
1400087a2  add rax, r11
1400087a5  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x21]
1400087ab  vpcmpeqb ymm4, ymm4, ymm2
1400087af  vpand ymm3, ymm3, ymm4
1400087b3  vpmovmskb r11d, ymm3
1400087b7  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx + 0x40]
1400087bd  popcnt r11d, r11d
1400087c2  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x41]
1400087c8  vpcmpeqb ymm4, ymm4, ymm2
1400087cc  vpand ymm3, ymm3, ymm4
1400087d0  vpmovmskb esi, ymm3
1400087d4  popcnt esi, esi
1400087d8  add rsi, r11
1400087db  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx + 0x60]
1400087e1  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x61]
1400087e7  add rsi, rax
1400087ea  vpcmpeqb ymm4, ymm4, ymm2
1400087ee  vpand ymm3, ymm3, ymm4
1400087f2  vpmovmskb eax, ymm3
1400087f6  popcnt eax, eax
1400087fa  add rax, rsi
1400087fd  sub rdx, -0x80
140008801  add r10d, -0x4
140008805  jne 0x140008780 <.text+0x7780>
14000880b  test r9b, 0x3
14000880f  je 0x14000887a <.text+0x787a>
140008811  add rcx, rdx
140008814  inc rcx
140008817  inc r8b
14000881a  movzx edx, r8b
14000881e  and edx, 0x3
140008821  shl edx, 0x5
140008824  xor r8d, r8d
140008827  vpbroadcastd ymm0, dword ptr [rip + 0x1bc90] # 0x1400244c0
140008830  vpbroadcastd ymm1, dword ptr [rip + 0x1bc8b] # 0x1400244c4
140008839  vpbroadcastd ymm2, dword ptr [rip + 0x1bc86] # 0x1400244c8
140008842  nop word ptr cs:[rax + rax]
140008850  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + r8 - 0x1]
140008857  vpand ymm4, ymm1, ymmword ptr [rcx + r8]
14000885d  vpcmpeqb ymm4, ymm4, ymm2
140008861  vpand ymm3, ymm3, ymm4
140008865  vpmovmskb r9d, ymm3
140008869  popcnt r9d, r9d
14000886e  add rax, r9
140008871  add r8, 0x20
140008875  cmp edx, r8d
140008878  jne 0x140008850 <.text+0x7850>
14000887a  pop rsi
14000887b  vzeroupper
14000887e  ret
14000887f  nop
