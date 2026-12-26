140008c80  push rsi
140008c81  push rdi
140008c82  test edx, edx
140008c84  jle 0x140008c9f <.text+0x7c9f>
140008c86  lea r8d, [rdx - 0x1]
140008c8a  shr r8d, 0x5
140008c8e  cmp edx, 0xe1
140008c94  jae 0x140008ca4 <.text+0x7ca4>
140008c96  xor edx, edx
140008c98  xor eax, eax
140008c9a  jmp 0x140008d73 <.text+0x7d73>
140008c9f  xor eax, eax
140008ca1  pop rdi
140008ca2  pop rsi
140008ca3  ret
140008ca4  lea r9d, [r8 + 0x1]
140008ca8  mov r10d, r9d
140008cab  and r10d, -0x8
140008caf  xor edx, edx
140008cb1  vpbroadcastd ymm0, dword ptr [rip + 0x1b752] # 0x14002440c
140008cba  xor eax, eax
140008cbc  nop dword ptr [rax]
140008cc0  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx]
140008cc5  vpmovmskb r11d, ymm1
140008cc9  popcnt r11d, r11d
140008cce  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x20]
140008cd4  add rax, r11
140008cd7  vpmovmskb r11d, ymm1
140008cdb  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x40]
140008ce1  popcnt r11d, r11d
140008ce6  vpmovmskb esi, ymm1
140008cea  popcnt esi, esi
140008cee  add rsi, r11
140008cf1  add rsi, rax
140008cf4  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x60]
140008cfa  vpmovmskb eax, ymm1
140008cfe  popcnt eax, eax
140008d02  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x80]
140008d0b  vpmovmskb r11d, ymm1
140008d0f  popcnt r11d, r11d
140008d14  add r11, rax
140008d17  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xa0]
140008d20  vpmovmskb eax, ymm1
140008d24  xor edi, edi
140008d26  popcnt edi, eax
140008d2a  add rdi, r11
140008d2d  add rdi, rsi
140008d30  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xc0]
140008d39  vpmovmskb eax, ymm1
140008d3d  xor r11d, r11d
140008d40  popcnt r11d, eax
140008d45  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xe0]
140008d4e  vpmovmskb eax, ymm1
140008d52  popcnt eax, eax
140008d56  add rax, r11
140008d59  add rax, rdi
140008d5c  add rdx, 0x100
140008d63  add r10d, -0x8
140008d67  jne 0x140008cc0 <.text+0x7cc0>
140008d6d  test r9b, 0x7
140008d71  je 0x140008dab <.text+0x7dab>
140008d73  add rcx, rdx
140008d76  inc r8b
140008d79  movzx edx, r8b
140008d7d  and edx, 0x7
140008d80  shl edx, 0x5
140008d83  xor r8d, r8d
140008d86  vpbroadcastd ymm0, dword ptr [rip + 0x1b67d] # 0x14002440c
140008d8f  nop
140008d90  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140008d96  vpmovmskb r9d, ymm1
140008d9a  popcnt r9d, r9d
140008d9f  add rax, r9
140008da2  add r8, 0x20
140008da6  cmp edx, r8d
140008da9  jne 0x140008d90 <.text+0x7d90>
140008dab  pop rdi
140008dac  pop rsi
140008dad  vzeroupper
140008db0  ret
140008db1  nop word ptr cs:[rax + rax]
