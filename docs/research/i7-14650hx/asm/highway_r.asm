140005b50  push rsi
140005b51  test edx, edx
140005b53  jle 0x140005b7a <.text+0x4b7a>
140005b55  mov r9d, edx
140005b58  dec r9
140005b5b  shr r9, 0x5
140005b5f  inc r9
140005b62  mov r8d, r9d
140005b65  and r8d, 0x7
140005b69  cmp edx, 0xe1
140005b6f  jae 0x140005b7e <.text+0x4b7e>
140005b71  xor edx, edx
140005b73  xor eax, eax
140005b75  jmp 0x140005c43 <.text+0x4c43>
140005b7a  xor eax, eax
140005b7c  pop rsi
140005b7d  ret
140005b7e  and r9, -0x8
140005b82  xor edx, edx
140005b84  vpbroadcastd ymm0, dword ptr [rip + 0x1e87f] # 0x14002440c
140005b8d  xor eax, eax
140005b8f  nop
140005b90  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx]
140005b95  vpmovmskb r10d, ymm1
140005b99  popcnt r10d, r10d
140005b9e  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x20]
140005ba4  add rax, r10
140005ba7  vpmovmskb r10d, ymm1
140005bab  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x40]
140005bb1  popcnt r10d, r10d
140005bb6  vpmovmskb r11d, ymm1
140005bba  popcnt r11d, r11d
140005bbf  add r11, r10
140005bc2  add r11, rax
140005bc5  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x60]
140005bcb  vpmovmskb eax, ymm1
140005bcf  popcnt eax, eax
140005bd3  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x80]
140005bdc  vpmovmskb r10d, ymm1
140005be0  popcnt r10d, r10d
140005be5  add r10, rax
140005be8  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xa0]
140005bf1  vpmovmskb eax, ymm1
140005bf5  xor esi, esi
140005bf7  popcnt esi, eax
140005bfb  add rsi, r10
140005bfe  add rsi, r11
140005c01  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xc0]
140005c0a  vpmovmskb eax, ymm1
140005c0e  xor r10d, r10d
140005c11  popcnt r10d, eax
140005c16  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xe0]
140005c1f  vpmovmskb eax, ymm1
140005c23  popcnt eax, eax
140005c27  add rax, r10
140005c2a  add rax, rsi
140005c2d  add rdx, 0x100
140005c34  add r9, -0x8
140005c38  jne 0x140005b90 <.text+0x4b90>
140005c3e  test r8, r8
140005c41  je 0x140005c7a <.text+0x4c7a>
140005c43  add rcx, rdx
140005c46  shl r8d, 0x5
140005c4a  xor edx, edx
140005c4c  vpbroadcastd ymm0, dword ptr [rip + 0x1e7b7] # 0x14002440c
140005c55  nop word ptr cs:[rax + rax]
140005c60  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx]
140005c65  vpmovmskb r9d, ymm1
140005c69  popcnt r9d, r9d
140005c6e  add rax, r9
140005c71  add rdx, 0x20
140005c75  cmp r8, rdx
140005c78  jne 0x140005c60 <.text+0x4c60>
140005c7a  pop rsi
140005c7b  vzeroupper
140005c7e  ret
140005c7f  nop
