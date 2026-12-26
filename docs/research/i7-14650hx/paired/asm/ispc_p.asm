140008f50  push rsi
140008f51  test edx, edx
140008f53  jle 0x140008f6b <.text+0x7f6b>
140008f55  lea r8d, [rdx - 0x1]
140008f59  shr r8d, 0x5
140008f5d  cmp edx, 0x61
140008f60  jae 0x140008f6f <.text+0x7f6f>
140008f62  xor edx, edx
140008f64  xor eax, eax
140008f66  jmp 0x140009031 <.text+0x8031>
140008f6b  xor eax, eax
140008f6d  pop rsi
140008f6e  ret
140008f6f  lea r9d, [r8 + 0x1]
140008f73  mov r10d, r9d
140008f76  and r10d, -0x4
140008f7a  xor edx, edx
140008f7c  vpbroadcastd ymm0, dword ptr [rip + 0x1b53b] # 0x1400244c0
140008f85  vpbroadcastd ymm1, dword ptr [rip + 0x1b536] # 0x1400244c4
140008f8e  vpbroadcastd ymm2, dword ptr [rip + 0x1b531] # 0x1400244c8
140008f97  xor eax, eax
140008f99  nop dword ptr [rax]
140008fa0  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx]
140008fa5  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x1]
140008fab  vpcmpeqb ymm4, ymm4, ymm2
140008faf  vpand ymm3, ymm3, ymm4
140008fb3  vpmovmskb r11d, ymm3
140008fb7  popcnt r11d, r11d
140008fbc  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx + 0x20]
140008fc2  add rax, r11
140008fc5  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x21]
140008fcb  vpcmpeqb ymm4, ymm4, ymm2
140008fcf  vpand ymm3, ymm3, ymm4
140008fd3  vpmovmskb r11d, ymm3
140008fd7  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx + 0x40]
140008fdd  popcnt r11d, r11d
140008fe2  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x41]
140008fe8  vpcmpeqb ymm4, ymm4, ymm2
140008fec  vpand ymm3, ymm3, ymm4
140008ff0  vpmovmskb esi, ymm3
140008ff4  popcnt esi, esi
140008ff8  add rsi, r11
140008ffb  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdx + 0x60]
140009001  vpand ymm4, ymm1, ymmword ptr [rcx + rdx + 0x61]
140009007  add rsi, rax
14000900a  vpcmpeqb ymm4, ymm4, ymm2
14000900e  vpand ymm3, ymm3, ymm4
140009012  vpmovmskb eax, ymm3
140009016  popcnt eax, eax
14000901a  add rax, rsi
14000901d  sub rdx, -0x80
140009021  add r10d, -0x4
140009025  jne 0x140008fa0 <.text+0x7fa0>
14000902b  test r9b, 0x3
14000902f  je 0x14000909a <.text+0x809a>
140009031  add rcx, rdx
140009034  inc rcx
140009037  inc r8b
14000903a  movzx edx, r8b
14000903e  and edx, 0x3
140009041  shl edx, 0x5
140009044  xor r8d, r8d
140009047  vpbroadcastd ymm0, dword ptr [rip + 0x1b470] # 0x1400244c0
140009050  vpbroadcastd ymm1, dword ptr [rip + 0x1b46b] # 0x1400244c4
140009059  vpbroadcastd ymm2, dword ptr [rip + 0x1b466] # 0x1400244c8
140009062  nop word ptr cs:[rax + rax]
140009070  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + r8 - 0x1]
140009077  vpand ymm4, ymm1, ymmword ptr [rcx + r8]
14000907d  vpcmpeqb ymm4, ymm4, ymm2
140009081  vpand ymm3, ymm3, ymm4
140009085  vpmovmskb r9d, ymm3
140009089  popcnt r9d, r9d
14000908e  add rax, r9
140009091  add r8, 0x20
140009095  cmp edx, r8d
140009098  jne 0x140009070 <.text+0x8070>
14000909a  pop rsi
14000909b  vzeroupper
14000909e  ret
14000909f  nop
