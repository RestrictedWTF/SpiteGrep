140005830  push rsi
140005831  push rdi
140005832  sub rsp, 0x18
140005836  vmovdqa xmmword ptr [rsp], xmm6
14000583b  cmp edx, 0x20
14000583e  jae 0x140005847 <.text+0x4847>
140005840  xor eax, eax
140005842  jmp 0x140005999 <.text+0x4999>
140005847  movsxd rax, edx
14000584a  add rax, -0x20
14000584e  mov r9, rax
140005851  shr r9, 0x5
140005855  inc r9
140005858  mov edx, r9d
14000585b  and edx, 0x3
14000585e  cmp rax, 0x60
140005862  jae 0x14000586e <.text+0x486e>
140005864  xor r8d, r8d
140005867  xor eax, eax
140005869  jmp 0x140005940 <.text+0x4940>
14000586e  and r9, -0x4
140005872  xor r8d, r8d
140005875  vpbroadcastd ymm0, dword ptr [rip + 0x1eb8e] # 0x14002440c
14000587e  vpbroadcastd ymm1, dword ptr [rip + 0x1eb81] # 0x140024408
140005887  xor eax, eax
140005889  nop dword ptr [rax]
140005890  vmovdqu ymm3, ymmword ptr [rcx]
140005894  vmovdqu ymm4, ymmword ptr [rcx + 0x20]
140005899  vmovdqu ymm5, ymmword ptr [rcx + 0x40]
14000589e  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
1400058a3  vpcmpeqb ymm6, ymm3, ymm0
1400058a7  vpmovmskb r10d, ymm6
1400058ab  vpcmpeqb ymm3, ymm3, ymm1
1400058af  vpmovmskb r11d, ymm3
1400058b3  popcnt r10d, r10d
1400058b8  add r8, r10
1400058bb  xor r10d, r10d
1400058be  popcnt r10d, r11d
1400058c3  add rax, r10
1400058c6  vpcmpeqb ymm3, ymm4, ymm0
1400058ca  vpmovmskb r10d, ymm3
1400058ce  vpcmpeqb ymm3, ymm4, ymm1
1400058d2  vpmovmskb r11d, ymm3
1400058d6  popcnt r10d, r10d
1400058db  popcnt r11d, r11d
1400058e0  vpcmpeqb ymm3, ymm5, ymm0
1400058e4  vpmovmskb esi, ymm3
1400058e8  vpcmpeqb ymm3, ymm5, ymm1
1400058ec  vpmovmskb edi, ymm3
1400058f0  popcnt esi, esi
1400058f4  add rsi, r10
1400058f7  add rsi, r8
1400058fa  xor r10d, r10d
1400058fd  popcnt r10d, edi
140005902  add r10, r11
140005905  add r10, rax
140005908  sub rcx, -0x80
14000590c  vpcmpeqb ymm3, ymm2, ymm0
140005910  vpmovmskb eax, ymm3
140005914  vpcmpeqb ymm2, ymm2, ymm1
140005918  vpmovmskb r11d, ymm2
14000591c  xor r8d, r8d
14000591f  popcnt r8d, eax
140005924  add r8, rsi
140005927  xor eax, eax
140005929  popcnt eax, r11d
14000592e  add rax, r10
140005931  add r9, -0x4
140005935  jne 0x140005890 <.text+0x4890>
14000593b  test rdx, rdx
14000593e  je 0x140005992 <.text+0x4992>
140005940  shl edx, 0x5
140005943  xor r9d, r9d
140005946  vpbroadcastd ymm0, dword ptr [rip + 0x1eabd] # 0x14002440c
14000594f  vpbroadcastd ymm1, dword ptr [rip + 0x1eab0] # 0x140024408
140005958  nop dword ptr [rax + rax]
140005960  vmovdqu ymm2, ymmword ptr [rcx + r9]
140005966  vpcmpeqb ymm3, ymm2, ymm0
14000596a  vpmovmskb r10d, ymm3
14000596e  vpcmpeqb ymm2, ymm2, ymm1
140005972  vpmovmskb r11d, ymm2
140005976  popcnt r10d, r10d
14000597b  add r8, r10
14000597e  xor r10d, r10d
140005981  popcnt r10d, r11d
140005986  add rax, r10
140005989  add r9, 0x20
14000598d  cmp rdx, r9
140005990  jne 0x140005960 <.text+0x4960>
140005992  shl rax, 0x20
140005996  or rax, r8
140005999  vmovaps xmm6, xmmword ptr [rsp]
14000599e  add rsp, 0x18
1400059a2  pop rdi
1400059a3  pop rsi
1400059a4  vzeroupper
1400059a7  ret
