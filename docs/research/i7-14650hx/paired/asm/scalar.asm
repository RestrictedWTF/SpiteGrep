140006030  push r14
140006032  push rsi
140006033  push rdi
140006034  push rbx
140006035  test edx, edx
140006037  je 0x14000605a <.text+0x505a>
140006039  movsxd r8, edx
14000603c  cmp r9d, 0x2
140006040  je 0x140006061 <.text+0x5061>
140006042  cmp r9d, 0x1
140006046  jne 0x140006074 <.text+0x5074>
140006048  cmp edx, 0x4
14000604b  jae 0x140006087 <.text+0x5087>
14000604d  xor r9d, r9d
140006050  xor eax, eax
140006052  xor r10d, r10d
140006055  jmp 0x14000612d <.text+0x512d>
14000605a  xor eax, eax
14000605c  jmp 0x140006367 <.text+0x5367>
140006061  cmp edx, 0x4
140006064  jae 0x140006174 <.text+0x5174>
14000606a  xor eax, eax
14000606c  xor r9d, r9d
14000606f  jmp 0x140006244 <.text+0x5244>
140006074  cmp edx, 0x8
140006077  jae 0x14000629e <.text+0x529e>
14000607d  xor eax, eax
14000607f  xor r9d, r9d
140006082  jmp 0x14000633c <.text+0x533c>
140006087  and r8, -0x4
14000608b  xor r9d, r9d
14000608e  xor eax, eax
140006090  xor r10d, r10d
140006093  nop word ptr cs:[rax + rax]
1400060a0  movzx r11d, byte ptr [rcx + r10]
1400060a5  movzx ebx, byte ptr [rcx + r10 + 0x1]
1400060ab  xor esi, esi
1400060ad  cmp r11b, 0x52
1400060b1  sete sil
1400060b5  xor edi, edi
1400060b7  cmp r11b, 0xa
1400060bb  sete dil
1400060bf  add rax, rdi
1400060c2  add r9, rsi
1400060c5  xor esi, esi
1400060c7  cmp bl, 0x52
1400060ca  sete sil
1400060ce  xor edi, edi
1400060d0  cmp bl, 0xa
1400060d3  sete dil
1400060d7  movzx ebx, byte ptr [rcx + r10 + 0x2]
1400060dd  xor r11d, r11d
1400060e0  cmp bl, 0x52
1400060e3  sete r11b
1400060e7  xor r14d, r14d
1400060ea  cmp bl, 0xa
1400060ed  sete r14b
1400060f1  add r14, rdi
1400060f4  add r14, rax
1400060f7  add r11, rsi
1400060fa  add r11, r9
1400060fd  movzx ebx, byte ptr [rcx + r10 + 0x3]
140006103  add r10, 0x4
140006107  xor r9d, r9d
14000610a  cmp bl, 0x52
14000610d  sete r9b
140006111  xor eax, eax
140006113  cmp bl, 0xa
140006116  sete al
140006119  add rax, r14
14000611c  add r9, r11
14000611f  cmp r8, r10
140006122  jne 0x1400060a0 <.text+0x50a0>
140006128  test dl, 0x3
14000612b  je 0x140006168 <.text+0x5168>
14000612d  and edx, 0x3
140006130  add rcx, r10
140006133  xor r8d, r8d
140006136  nop word ptr cs:[rax + rax]
140006140  movzx r10d, byte ptr [rcx + r8]
140006145  xor r11d, r11d
140006148  cmp r10b, 0x52
14000614c  sete r11b
140006150  xor esi, esi
140006152  cmp r10b, 0xa
140006156  sete sil
14000615a  add rax, rsi
14000615d  add r9, r11
140006160  inc r8
140006163  cmp rdx, r8
140006166  jne 0x140006140 <.text+0x5140>
140006168  shl rax, 0x20
14000616c  or rax, r9
14000616f  jmp 0x140006367 <.text+0x5367>
140006174  and r8, -0x4
140006178  xor eax, eax
14000617a  xor r9d, r9d
14000617d  jmp 0x1400061ae <.text+0x51ae>
14000617f  nop
140006180  movzx ebx, byte ptr [rcx + r9 + 0x4]
140006186  and bl, -0x2
140006189  xor edi, edi
14000618b  cmp bl, 0x38
14000618e  sete dil
140006192  add r10, rax
140006195  add r11, r10
140006198  add rsi, r11
14000619b  mov rax, rsi
14000619e  add rax, rdi
1400061a1  add r9, 0x4
1400061a5  cmp r8, r9
1400061a8  je 0x14000623b <.text+0x523b>
1400061ae  cmp byte ptr [rcx + r9], 0x3d
1400061b3  jne 0x1400061f0 <.text+0x51f0>
1400061b5  movzx r11d, byte ptr [rcx + r9 + 0x1]
1400061bb  and r11b, -0x2
1400061bf  xor r10d, r10d
1400061c2  cmp r11b, 0x38
1400061c6  sete r10b
1400061ca  cmp byte ptr [rcx + r9 + 0x1], 0x3d
1400061d0  je 0x1400061fb <.text+0x51fb>
1400061d2  xor r11d, r11d
1400061d5  cmp byte ptr [rcx + r9 + 0x2], 0x3d
1400061db  je 0x140006216 <.text+0x5216>
1400061dd  xor esi, esi
1400061df  cmp byte ptr [rcx + r9 + 0x3], 0x3d
1400061e5  je 0x140006180 <.text+0x5180>
1400061e7  jmp 0x140006234 <.text+0x5234>
1400061e9  nop dword ptr [rax]
1400061f0  xor r10d, r10d
1400061f3  cmp byte ptr [rcx + r9 + 0x1], 0x3d
1400061f9  jne 0x1400061d2 <.text+0x51d2>
1400061fb  movzx ebx, byte ptr [rcx + r9 + 0x2]
140006201  and bl, -0x2
140006204  xor r11d, r11d
140006207  cmp bl, 0x38
14000620a  sete r11b
14000620e  cmp byte ptr [rcx + r9 + 0x2], 0x3d
140006214  jne 0x1400061dd <.text+0x51dd>
140006216  movzx ebx, byte ptr [rcx + r9 + 0x3]
14000621c  and bl, -0x2
14000621f  xor esi, esi
140006221  cmp bl, 0x38
140006224  sete sil
140006228  cmp byte ptr [rcx + r9 + 0x3], 0x3d
14000622e  je 0x140006180 <.text+0x5180>
140006234  xor edi, edi
140006236  jmp 0x140006192 <.text+0x5192>
14000623b  test dl, 0x3
14000623e  je 0x140006367 <.text+0x5367>
140006244  and edx, 0x3
140006247  add rcx, r9
14000624a  inc rcx
14000624d  xor r8d, r8d
140006250  jmp 0x140006283 <.text+0x5283>
140006252  nop word ptr cs:[rax + rax]
140006260  movzx r10d, byte ptr [rcx + r8]
140006265  and r10b, -0x2
140006269  xor r9d, r9d
14000626c  cmp r10b, 0x38
140006270  sete r9b
140006274  add rax, r9
140006277  inc r8
14000627a  cmp rdx, r8
14000627d  je 0x140006367 <.text+0x5367>
140006283  cmp byte ptr [rcx + r8 - 0x1], 0x3d
140006289  je 0x140006260 <.text+0x5260>
14000628b  xor r9d, r9d
14000628e  add rax, r9
140006291  inc r8
140006294  cmp rdx, r8
140006297  jne 0x140006283 <.text+0x5283>
140006299  jmp 0x140006367 <.text+0x5367>
14000629e  and r8, -0x8
1400062a2  xor eax, eax
1400062a4  xor r9d, r9d
1400062a7  nop word ptr [rax + rax]
1400062b0  xor r10d, r10d
1400062b3  cmp byte ptr [rcx + r9], 0x52
1400062b8  sete r10b
1400062bc  add rax, r10
1400062bf  xor r11d, r11d
1400062c2  cmp byte ptr [rcx + r9 + 0x1], 0x52
1400062c8  sete r11b
1400062cc  xor r10d, r10d
1400062cf  cmp byte ptr [rcx + r9 + 0x2], 0x52
1400062d5  sete r10b
1400062d9  add r10, r11
1400062dc  add r10, rax
1400062df  xor eax, eax
1400062e1  cmp byte ptr [rcx + r9 + 0x3], 0x52
1400062e7  sete al
1400062ea  xor r11d, r11d
1400062ed  cmp byte ptr [rcx + r9 + 0x4], 0x52
1400062f3  sete r11b
1400062f7  add r11, rax
1400062fa  xor esi, esi
1400062fc  cmp byte ptr [rcx + r9 + 0x5], 0x52
140006302  sete sil
140006306  add rsi, r11
140006309  add rsi, r10
14000630c  xor r10d, r10d
14000630f  cmp byte ptr [rcx + r9 + 0x6], 0x52
140006315  sete r10b
140006319  xor eax, eax
14000631b  cmp byte ptr [rcx + r9 + 0x7], 0x52
140006321  lea r9, [r9 + 0x8]
140006325  sete al
140006328  add rax, r10
14000632b  add rax, rsi
14000632e  cmp r8, r9
140006331  jne 0x1400062b0 <.text+0x52b0>
140006337  test dl, 0x7
14000633a  je 0x140006367 <.text+0x5367>
14000633c  and edx, 0x7
14000633f  add rcx, r9
140006342  xor r8d, r8d
140006345  nop word ptr cs:[rax + rax]
140006350  xor r9d, r9d
140006353  cmp byte ptr [rcx + r8], 0x52
140006358  sete r9b
14000635c  add rax, r9
14000635f  inc r8
140006362  cmp rdx, r8
140006365  jne 0x140006350 <.text+0x5350>
140006367  pop rbx
140006368  pop rdi
140006369  pop rsi
14000636a  pop r14
14000636c  ret
