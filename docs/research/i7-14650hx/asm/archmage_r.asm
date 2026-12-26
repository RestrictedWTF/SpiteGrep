140004550  cmp edx, 0x20
140004553  jae 0x140004558 <.text+0x3558>
140004555  xor eax, eax
140004557  ret
140004558  movsxd rax, edx
14000455b  add rax, -0x20
14000455f  mov r8, rax
140004562  shr r8, 0x5
140004566  inc r8
140004569  mov edx, r8d
14000456c  and edx, 0x7
14000456f  cmp rax, 0xe0
140004575  jae 0x14000457e <.text+0x357e>
140004577  xor eax, eax
140004579  jmp 0x14000463d <.text+0x363d>
14000457e  and r8, -0x8
140004582  xor eax, eax
140004584  vpbroadcastd ymm0, dword ptr [rip + 0x1fe7f] # 0x14002440c
14000458d  nop dword ptr [rax]
140004590  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx]
140004594  vpmovmskb r9d, ymm1
140004598  popcnt r9d, r9d
14000459d  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x20]
1400045a2  add rax, r9
1400045a5  vpmovmskb r9d, ymm1
1400045a9  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x40]
1400045ae  popcnt r9d, r9d
1400045b3  vpmovmskb r10d, ymm1
1400045b7  popcnt r10d, r10d
1400045bc  add r10, r9
1400045bf  add r10, rax
1400045c2  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x60]
1400045c7  vpmovmskb eax, ymm1
1400045cb  popcnt eax, eax
1400045cf  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0x80]
1400045d7  vpmovmskb r9d, ymm1
1400045db  popcnt r9d, r9d
1400045e0  add r9, rax
1400045e3  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xa0]
1400045eb  vpmovmskb eax, ymm1
1400045ef  xor r11d, r11d
1400045f2  popcnt r11d, eax
1400045f7  add r11, r9
1400045fa  add r11, r10
1400045fd  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xc0]
140004605  vpmovmskb eax, ymm1
140004609  xor r9d, r9d
14000460c  popcnt r9d, eax
140004611  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + 0xe0]
140004619  add rcx, 0x100
140004620  vpmovmskb eax, ymm1
140004624  popcnt eax, eax
140004628  add rax, r9
14000462b  add rax, r11
14000462e  add r8, -0x8
140004632  jne 0x140004590 <.text+0x3590>
140004638  test rdx, rdx
14000463b  je 0x14000466b <.text+0x366b>
14000463d  shl edx, 0x5
140004640  xor r8d, r8d
140004643  vpbroadcastd ymm0, dword ptr [rip + 0x1fdc0] # 0x14002440c
14000464c  nop dword ptr [rax]
140004650  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140004656  vpmovmskb r9d, ymm1
14000465a  popcnt r9d, r9d
14000465f  add rax, r9
140004662  add r8, 0x20
140004666  cmp rdx, r8
140004669  jne 0x140004650 <.text+0x3650>
14000466b  vzeroupper
14000466e  ret
