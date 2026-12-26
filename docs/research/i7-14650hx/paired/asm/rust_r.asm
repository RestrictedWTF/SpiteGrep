140005d00  cmp edx, 0x20
140005d03  jae 0x140005d08 <.text+0x4d08>
140005d05  xor eax, eax
140005d07  ret
140005d08  movsxd rax, edx
140005d0b  add rax, -0x20
140005d0f  mov r8, rax
140005d12  shr r8, 0x5
140005d16  inc r8
140005d19  mov edx, r8d
140005d1c  and edx, 0x7
140005d1f  cmp rax, 0xe0
140005d25  jae 0x140005d2e <.text+0x4d2e>
140005d27  xor eax, eax
140005d29  jmp 0x140005ded <.text+0x4ded>
140005d2e  and r8, -0x8
140005d32  xor eax, eax
140005d34  vpbroadcastd ymm0, dword ptr [rip + 0x1e6cf] # 0x14002440c
140005d3d  nop dword ptr [rax]
140005d40  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx]
140005d44  vpmovmskb r9d, ymm1
140005d48  popcnt r9d, r9d
140005d4d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x20]
140005d52  add rax, r9
140005d55  vpmovmskb r9d, ymm1
140005d59  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x40]
140005d5e  popcnt r9d, r9d
140005d63  vpmovmskb r10d, ymm1
140005d67  popcnt r10d, r10d
140005d6c  add r10, r9
140005d6f  add r10, rax
140005d72  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x60]
140005d77  vpmovmskb eax, ymm1
140005d7b  popcnt eax, eax
140005d7f  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x80]
140005d87  vpmovmskb r9d, ymm1
140005d8b  popcnt r9d, r9d
140005d90  add r9, rax
140005d93  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xa0]
140005d9b  vpmovmskb eax, ymm1
140005d9f  xor r11d, r11d
140005da2  popcnt r11d, eax
140005da7  add r11, r9
140005daa  add r11, r10
140005dad  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xc0]
140005db5  vpmovmskb eax, ymm1
140005db9  xor r9d, r9d
140005dbc  popcnt r9d, eax
140005dc1  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xe0]
140005dc9  add rcx, 0x100
140005dd0  vpmovmskb eax, ymm1
140005dd4  popcnt eax, eax
140005dd8  add rax, r9
140005ddb  add rax, r11
140005dde  add r8, -0x8
140005de2  jne 0x140005d40 <.text+0x4d40>
140005de8  test rdx, rdx
140005deb  je 0x140005e1b <.text+0x4e1b>
140005ded  shl edx, 0x5
140005df0  xor r8d, r8d
140005df3  vpbroadcastd ymm0, dword ptr [rip + 0x1e610] # 0x14002440c
140005dfc  nop dword ptr [rax]
140005e00  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140005e06  vpmovmskb r9d, ymm1
140005e0a  popcnt r9d, r9d
140005e0f  add rax, r9
140005e12  add r8, 0x20
140005e16  cmp rdx, r8
140005e19  jne 0x140005e00 <.text+0x4e00>
140005e1b  vzeroupper
140005e1e  ret
