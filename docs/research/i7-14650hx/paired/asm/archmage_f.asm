140004420  push rsi
140004421  push rdi
140004422  sub rsp, 0x18
140004426  vmovdqa xmmword ptr [rsp], xmm6
14000442b  cmp edx, 0x20
14000442e  jae 0x140004437 <.text+0x3437>
140004430  xor eax, eax
140004432  jmp 0x140004589 <.text+0x3589>
140004437  movsxd rax, edx
14000443a  add rax, -0x20
14000443e  mov r9, rax
140004441  shr r9, 0x5
140004445  inc r9
140004448  mov edx, r9d
14000444b  and edx, 0x3
14000444e  cmp rax, 0x60
140004452  jae 0x14000445e <.text+0x345e>
140004454  xor r8d, r8d
140004457  xor eax, eax
140004459  jmp 0x140004530 <.text+0x3530>
14000445e  and r9, -0x4
140004462  xor r8d, r8d
140004465  vpbroadcastd ymm0, dword ptr [rip + 0x1ff9e] # 0x14002440c
14000446e  vpbroadcastd ymm1, dword ptr [rip + 0x1ff91] # 0x140024408
140004477  xor eax, eax
140004479  nop dword ptr [rax]
140004480  vmovdqu ymm3, ymmword ptr [rcx]
140004484  vmovdqu ymm4, ymmword ptr [rcx + 0x20]
140004489  vmovdqu ymm5, ymmword ptr [rcx + 0x40]
14000448e  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140004493  vpcmpeqb ymm6, ymm3, ymm0
140004497  vpmovmskb r10d, ymm6
14000449b  vpcmpeqb ymm3, ymm3, ymm1
14000449f  vpmovmskb r11d, ymm3
1400044a3  popcnt r10d, r10d
1400044a8  add r8, r10
1400044ab  xor r10d, r10d
1400044ae  popcnt r10d, r11d
1400044b3  add rax, r10
1400044b6  vpcmpeqb ymm3, ymm4, ymm0
1400044ba  vpmovmskb r10d, ymm3
1400044be  vpcmpeqb ymm3, ymm4, ymm1
1400044c2  vpmovmskb r11d, ymm3
1400044c6  popcnt r10d, r10d
1400044cb  popcnt r11d, r11d
1400044d0  vpcmpeqb ymm3, ymm5, ymm0
1400044d4  vpmovmskb esi, ymm3
1400044d8  vpcmpeqb ymm3, ymm5, ymm1
1400044dc  vpmovmskb edi, ymm3
1400044e0  popcnt esi, esi
1400044e4  add rsi, r10
1400044e7  add rsi, r8
1400044ea  xor r10d, r10d
1400044ed  popcnt r10d, edi
1400044f2  add r10, r11
1400044f5  add r10, rax
1400044f8  sub rcx, -0x80
1400044fc  vpcmpeqb ymm3, ymm2, ymm0
140004500  vpmovmskb eax, ymm3
140004504  vpcmpeqb ymm2, ymm2, ymm1
140004508  vpmovmskb r11d, ymm2
14000450c  xor r8d, r8d
14000450f  popcnt r8d, eax
140004514  add r8, rsi
140004517  xor eax, eax
140004519  popcnt eax, r11d
14000451e  add rax, r10
140004521  add r9, -0x4
140004525  jne 0x140004480 <.text+0x3480>
14000452b  test rdx, rdx
14000452e  je 0x140004582 <.text+0x3582>
140004530  shl edx, 0x5
140004533  xor r9d, r9d
140004536  vpbroadcastd ymm0, dword ptr [rip + 0x1fecd] # 0x14002440c
14000453f  vpbroadcastd ymm1, dword ptr [rip + 0x1fec0] # 0x140024408
140004548  nop dword ptr [rax + rax]
140004550  vmovdqu ymm2, ymmword ptr [rcx + r9]
140004556  vpcmpeqb ymm3, ymm2, ymm0
14000455a  vpmovmskb r10d, ymm3
14000455e  vpcmpeqb ymm2, ymm2, ymm1
140004562  vpmovmskb r11d, ymm2
140004566  popcnt r10d, r10d
14000456b  add r8, r10
14000456e  xor r10d, r10d
140004571  popcnt r10d, r11d
140004576  add rax, r10
140004579  add r9, 0x20
14000457d  cmp rdx, r9
140004580  jne 0x140004550 <.text+0x3550>
140004582  shl rax, 0x20
140004586  or rax, r8
140004589  vmovaps xmm6, xmmword ptr [rsp]
14000458e  add rsp, 0x18
140004592  pop rdi
140004593  pop rsi
140004594  vzeroupper
140004597  ret
