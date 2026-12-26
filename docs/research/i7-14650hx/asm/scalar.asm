140005810  push r14
140005812  push rsi
140005813  push rdi
140005814  push rbx
140005815  test edx, edx
140005817  je 0x14000583a <.text+0x483a>
140005819  movsxd r8, edx
14000581c  cmp r9d, 0x2
140005820  je 0x140005841 <.text+0x4841>
140005822  cmp r9d, 0x1
140005826  jne 0x140005854 <.text+0x4854>
140005828  cmp edx, 0x4
14000582b  jae 0x140005867 <.text+0x4867>
14000582d  xor r9d, r9d
140005830  xor eax, eax
140005832  xor r10d, r10d
140005835  jmp 0x14000590d <.text+0x490d>
14000583a  xor eax, eax
14000583c  jmp 0x140005b47 <.text+0x4b47>
140005841  cmp edx, 0x4
140005844  jae 0x140005954 <.text+0x4954>
14000584a  xor eax, eax
14000584c  xor r9d, r9d
14000584f  jmp 0x140005a24 <.text+0x4a24>
140005854  cmp edx, 0x8
140005857  jae 0x140005a7e <.text+0x4a7e>
14000585d  xor eax, eax
14000585f  xor r9d, r9d
140005862  jmp 0x140005b1c <.text+0x4b1c>
140005867  and r8, -0x4
14000586b  xor r9d, r9d
14000586e  xor eax, eax
140005870  xor r10d, r10d
140005873  nop word ptr cs:[rax + rax]
140005880  movzx r11d, byte ptr [rcx + r10]
140005885  movzx ebx, byte ptr [rcx + r10 + 0x1]
14000588b  xor esi, esi
14000588d  cmp r11b, 0x52
140005891  sete sil
140005895  xor edi, edi
140005897  cmp r11b, 0xa
14000589b  sete dil
14000589f  add rax, rdi
1400058a2  add r9, rsi
1400058a5  xor esi, esi
1400058a7  cmp bl, 0x52
1400058aa  sete sil
1400058ae  xor edi, edi
1400058b0  cmp bl, 0xa
1400058b3  sete dil
1400058b7  movzx ebx, byte ptr [rcx + r10 + 0x2]
1400058bd  xor r11d, r11d
1400058c0  cmp bl, 0x52
1400058c3  sete r11b
1400058c7  xor r14d, r14d
1400058ca  cmp bl, 0xa
1400058cd  sete r14b
1400058d1  add r14, rdi
1400058d4  add r14, rax
1400058d7  add r11, rsi
1400058da  add r11, r9
1400058dd  movzx ebx, byte ptr [rcx + r10 + 0x3]
1400058e3  add r10, 0x4
1400058e7  xor r9d, r9d
1400058ea  cmp bl, 0x52
1400058ed  sete r9b
1400058f1  xor eax, eax
1400058f3  cmp bl, 0xa
1400058f6  sete al
1400058f9  add rax, r14
1400058fc  add r9, r11
1400058ff  cmp r8, r10
140005902  jne 0x140005880 <.text+0x4880>
140005908  test dl, 0x3
14000590b  je 0x140005948 <.text+0x4948>
14000590d  and edx, 0x3
140005910  add rcx, r10
140005913  xor r8d, r8d
140005916  nop word ptr cs:[rax + rax]
140005920  movzx r10d, byte ptr [rcx + r8]
140005925  xor r11d, r11d
140005928  cmp r10b, 0x52
14000592c  sete r11b
140005930  xor esi, esi
140005932  cmp r10b, 0xa
140005936  sete sil
14000593a  add rax, rsi
14000593d  add r9, r11
140005940  inc r8
140005943  cmp rdx, r8
140005946  jne 0x140005920 <.text+0x4920>
140005948  shl rax, 0x20
14000594c  or rax, r9
14000594f  jmp 0x140005b47 <.text+0x4b47>
140005954  and r8, -0x4
140005958  xor eax, eax
14000595a  xor r9d, r9d
14000595d  jmp 0x14000598e <.text+0x498e>
14000595f  nop
140005960  movzx ebx, byte ptr [rcx + r9 + 0x4]
140005966  and bl, -0x2
140005969  xor edi, edi
14000596b  cmp bl, 0x38
14000596e  sete dil
140005972  add r10, rax
140005975  add r11, r10
140005978  add rsi, r11
14000597b  mov rax, rsi
14000597e  add rax, rdi
140005981  add r9, 0x4
140005985  cmp r8, r9
140005988  je 0x140005a1b <.text+0x4a1b>
14000598e  cmp byte ptr [rcx + r9], 0x3d
140005993  jne 0x1400059d0 <.text+0x49d0>
140005995  movzx r11d, byte ptr [rcx + r9 + 0x1]
14000599b  and r11b, -0x2
14000599f  xor r10d, r10d
1400059a2  cmp r11b, 0x38
1400059a6  sete r10b
1400059aa  cmp byte ptr [rcx + r9 + 0x1], 0x3d
1400059b0  je 0x1400059db <.text+0x49db>
1400059b2  xor r11d, r11d
1400059b5  cmp byte ptr [rcx + r9 + 0x2], 0x3d
1400059bb  je 0x1400059f6 <.text+0x49f6>
1400059bd  xor esi, esi
1400059bf  cmp byte ptr [rcx + r9 + 0x3], 0x3d
1400059c5  je 0x140005960 <.text+0x4960>
1400059c7  jmp 0x140005a14 <.text+0x4a14>
1400059c9  nop dword ptr [rax]
1400059d0  xor r10d, r10d
1400059d3  cmp byte ptr [rcx + r9 + 0x1], 0x3d
1400059d9  jne 0x1400059b2 <.text+0x49b2>
1400059db  movzx ebx, byte ptr [rcx + r9 + 0x2]
1400059e1  and bl, -0x2
1400059e4  xor r11d, r11d
1400059e7  cmp bl, 0x38
1400059ea  sete r11b
1400059ee  cmp byte ptr [rcx + r9 + 0x2], 0x3d
1400059f4  jne 0x1400059bd <.text+0x49bd>
1400059f6  movzx ebx, byte ptr [rcx + r9 + 0x3]
1400059fc  and bl, -0x2
1400059ff  xor esi, esi
140005a01  cmp bl, 0x38
140005a04  sete sil
140005a08  cmp byte ptr [rcx + r9 + 0x3], 0x3d
140005a0e  je 0x140005960 <.text+0x4960>
140005a14  xor edi, edi
140005a16  jmp 0x140005972 <.text+0x4972>
140005a1b  test dl, 0x3
140005a1e  je 0x140005b47 <.text+0x4b47>
140005a24  and edx, 0x3
140005a27  add rcx, r9
140005a2a  inc rcx
140005a2d  xor r8d, r8d
140005a30  jmp 0x140005a63 <.text+0x4a63>
140005a32  nop word ptr cs:[rax + rax]
140005a40  movzx r10d, byte ptr [rcx + r8]
140005a45  and r10b, -0x2
140005a49  xor r9d, r9d
140005a4c  cmp r10b, 0x38
140005a50  sete r9b
140005a54  add rax, r9
140005a57  inc r8
140005a5a  cmp rdx, r8
140005a5d  je 0x140005b47 <.text+0x4b47>
140005a63  cmp byte ptr [rcx + r8 - 0x1], 0x3d
140005a69  je 0x140005a40 <.text+0x4a40>
140005a6b  xor r9d, r9d
140005a6e  add rax, r9
140005a71  inc r8
140005a74  cmp rdx, r8
140005a77  jne 0x140005a63 <.text+0x4a63>
140005a79  jmp 0x140005b47 <.text+0x4b47>
140005a7e  and r8, -0x8
140005a82  xor eax, eax
140005a84  xor r9d, r9d
140005a87  nop word ptr [rax + rax]
140005a90  xor r10d, r10d
140005a93  cmp byte ptr [rcx + r9], 0x52
140005a98  sete r10b
140005a9c  add rax, r10
140005a9f  xor r11d, r11d
140005aa2  cmp byte ptr [rcx + r9 + 0x1], 0x52
140005aa8  sete r11b
140005aac  xor r10d, r10d
140005aaf  cmp byte ptr [rcx + r9 + 0x2], 0x52
140005ab5  sete r10b
140005ab9  add r10, r11
140005abc  add r10, rax
140005abf  xor eax, eax
140005ac1  cmp byte ptr [rcx + r9 + 0x3], 0x52
140005ac7  sete al
140005aca  xor r11d, r11d
140005acd  cmp byte ptr [rcx + r9 + 0x4], 0x52
140005ad3  sete r11b
140005ad7  add r11, rax
140005ada  xor esi, esi
140005adc  cmp byte ptr [rcx + r9 + 0x5], 0x52
140005ae2  sete sil
140005ae6  add rsi, r11
140005ae9  add rsi, r10
140005aec  xor r10d, r10d
140005aef  cmp byte ptr [rcx + r9 + 0x6], 0x52
140005af5  sete r10b
140005af9  xor eax, eax
140005afb  cmp byte ptr [rcx + r9 + 0x7], 0x52
140005b01  lea r9, [r9 + 0x8]
140005b05  sete al
140005b08  add rax, r10
140005b0b  add rax, rsi
140005b0e  cmp r8, r9
140005b11  jne 0x140005a90 <.text+0x4a90>
140005b17  test dl, 0x7
140005b1a  je 0x140005b47 <.text+0x4b47>
140005b1c  and edx, 0x7
140005b1f  add rcx, r9
140005b22  xor r8d, r8d
140005b25  nop word ptr cs:[rax + rax]
140005b30  xor r9d, r9d
140005b33  cmp byte ptr [rcx + r8], 0x52
140005b38  sete r9b
140005b3c  add rax, r9
140005b3f  inc r8
140005b42  cmp rdx, r8
140005b45  jne 0x140005b30 <.text+0x4b30>
140005b47  pop rbx
140005b48  pop rdi
140005b49  pop rsi
140005b4a  pop r14
140005b4c  ret
