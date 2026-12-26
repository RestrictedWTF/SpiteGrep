1400090a0  push rsi
1400090a1  push rdi
1400090a2  test edx, edx
1400090a4  jle 0x1400091e8 <.text+0x81e8>
1400090aa  lea eax, [rdx - 0x1]
1400090ad  shr eax, 0x5
1400090b0  cmp edx, 0x61
1400090b3  jae 0x1400090bc <.text+0x80bc>
1400090b5  xor edx, edx
1400090b7  jmp 0x140009191 <.text+0x8191>
1400090bc  lea r9d, [rax + 0x1]
1400090c0  lea r10d, [8*rax + 0x8]
1400090c8  and r10d, -0x20
1400090cc  xor edx, edx
1400090ce  vpbroadcastd ymm0, dword ptr [rip + 0x1b335] # 0x14002440c
1400090d7  vpbroadcastd ymm1, dword ptr [rip + 0x1b328] # 0x140024408
1400090e0  xor r11d, r11d
1400090e3  nop word ptr cs:[rax + rax]
1400090f0  vmovdqu ymm2, ymmword ptr [rcx + 4*r11]
1400090f6  vpcmpeqb ymm3, ymm2, ymm0
1400090fa  vpmovmskb esi, ymm3
1400090fe  vpcmpeqb ymm2, ymm2, ymm1
140009102  vpmovmskb edi, ymm2
140009106  shl rdi, 0x20
14000910a  or rdi, rsi
14000910d  mov qword ptr [r8 + r11], rdi
140009111  vmovdqu ymm2, ymmword ptr [rcx + 4*r11 + 0x20]
140009118  vpcmpeqb ymm3, ymm2, ymm0
14000911c  vpmovmskb esi, ymm3
140009120  vpcmpeqb ymm2, ymm2, ymm1
140009124  vpmovmskb edi, ymm2
140009128  shl rdi, 0x20
14000912c  or rdi, rsi
14000912f  mov qword ptr [r8 + r11 + 0x8], rdi
140009134  vmovdqu ymm2, ymmword ptr [rcx + 4*r11 + 0x40]
14000913b  vpcmpeqb ymm3, ymm2, ymm0
14000913f  vpmovmskb esi, ymm3
140009143  vpcmpeqb ymm2, ymm2, ymm1
140009147  vpmovmskb edi, ymm2
14000914b  shl rdi, 0x20
14000914f  or rdi, rsi
140009152  mov qword ptr [r8 + r11 + 0x10], rdi
140009157  vmovdqu ymm2, ymmword ptr [rcx + 4*r11 + 0x60]
14000915e  vpcmpeqb ymm3, ymm2, ymm0
140009162  vpmovmskb esi, ymm3
140009166  vpcmpeqb ymm2, ymm2, ymm1
14000916a  vpmovmskb edi, ymm2
14000916e  shl rdi, 0x20
140009172  or rdi, rsi
140009175  mov qword ptr [r8 + r11 + 0x18], rdi
14000917a  sub rdx, -0x80
14000917e  add r11, 0x20
140009182  cmp r10d, r11d
140009185  jne 0x1400090f0 <.text+0x80f0>
14000918b  test r9b, 0x3
14000918f  je 0x1400091e8 <.text+0x81e8>
140009191  add rcx, rdx
140009194  shr rdx, 0x2
140009198  add r8, rdx
14000919b  inc al
14000919d  movzx eax, al
1400091a0  and eax, 0x3
1400091a3  shl eax, 0x3
1400091a6  xor edx, edx
1400091a8  vpbroadcastd ymm0, dword ptr [rip + 0x1b25b] # 0x14002440c
1400091b1  vpbroadcastd ymm1, dword ptr [rip + 0x1b24e] # 0x140024408
1400091ba  nop word ptr [rax + rax]
1400091c0  vmovdqu ymm2, ymmword ptr [rcx + 4*rdx]
1400091c5  vpcmpeqb ymm3, ymm2, ymm0
1400091c9  vpmovmskb r9d, ymm3
1400091cd  vpcmpeqb ymm2, ymm2, ymm1
1400091d1  vpmovmskb r10d, ymm2
1400091d5  shl r10, 0x20
1400091d9  or r10, r9
1400091dc  mov qword ptr [r8 + rdx], r10
1400091e0  add rdx, 0x8
1400091e4  cmp eax, edx
1400091e6  jne 0x1400091c0 <.text+0x81c0>
1400091e8  xor eax, eax
1400091ea  pop rdi
1400091eb  pop rsi
1400091ec  vzeroupper
1400091ef  ret
