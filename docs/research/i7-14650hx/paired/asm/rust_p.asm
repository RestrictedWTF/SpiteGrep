140005b80  push rsi
140005b81  push rdi
140005b82  sub rsp, 0x28
140005b86  mov eax, edx
140005b88  movsxd rdx, edx
140005b8b  lea r8, [rdx + 0x1]
140005b8f  cmp edx, -0x1
140005b92  je 0x140005ce3 <.text+0x4ce3>
140005b98  cmp eax, 0x20
140005b9b  jae 0x140005ba9 <.text+0x4ba9>
140005b9d  xor eax, eax
140005b9f  add rsp, 0x28
140005ba3  pop rdi
140005ba4  pop rsi
140005ba5  vzeroupper
140005ba8  ret
140005ba9  add rdx, -0x20
140005bad  mov r9, rdx
140005bb0  shr r9, 0x5
140005bb4  je 0x140005c71 <.text+0x4c71>
140005bba  inc r9
140005bbd  and r9, -0x2
140005bc1  xor edi, edi
140005bc3  vpbroadcastd ymm0, dword ptr [rip + 0x1e8f4] # 0x1400244c0
140005bcc  vpbroadcastd ymm1, dword ptr [rip + 0x1e8ef] # 0x1400244c4
140005bd5  vpbroadcastd ymm2, dword ptr [rip + 0x1e8ea] # 0x1400244c8
140005bde  xor eax, eax
140005be0  xor esi, esi
140005be2  nop word ptr cs:[rax + rax]
140005bf0  lea r11, [rdi + 0x21]
140005bf4  cmp r11, r8
140005bf7  ja 0x140005cc9 <.text+0x4cc9>
140005bfd  lea r10, [rdi + 0x20]
140005c01  lea r11, [rdi + 0x41]
140005c05  cmp r10, -0x22
140005c09  ja 0x140005ccc <.text+0x4ccc>
140005c0f  cmp r11, r8
140005c12  ja 0x140005ccc <.text+0x4ccc>
140005c18  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi]
140005c1d  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x1]
140005c23  vpcmpeqb ymm4, ymm4, ymm2
140005c27  vpand ymm3, ymm3, ymm4
140005c2b  vpmovmskb r10d, ymm3
140005c2f  popcnt r10d, r10d
140005c34  mov r11, rax
140005c37  add r11, r10
140005c3a  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi + 0x20]
140005c40  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x21]
140005c46  add rsi, 0x2
140005c4a  vpcmpeqb ymm4, ymm4, ymm2
140005c4e  vpand ymm3, ymm3, ymm4
140005c52  vpmovmskb eax, ymm3
140005c56  popcnt eax, eax
140005c5a  add rax, r11
140005c5d  add rdi, 0x40
140005c61  cmp r9, rsi
140005c64  jne 0x140005bf0 <.text+0x4bf0>
140005c66  test dl, 0x20
140005c69  jne 0x140005b9f <.text+0x4b9f>
140005c6f  jmp 0x140005c75 <.text+0x4c75>
140005c71  xor eax, eax
140005c73  xor esi, esi
140005c75  mov r10, rsi
140005c78  shl r10, 0x5
140005c7c  lea r11, [r10 + 0x21]
140005c80  cmp r10, -0x22
140005c84  ja 0x140005ccc <.text+0x4ccc>
140005c86  cmp r11, r8
140005c89  ja 0x140005ccc <.text+0x4ccc>
140005c8b  vmovdqu ymm0, ymmword ptr [rcx + r10]
140005c91  vmovdqu ymm1, ymmword ptr [rcx + r10 + 0x1]
140005c98  vpcmpeqb ymm0, ymm0, ymmword ptr [rip + 0x1e7c0] # 0x140024460
140005ca0  vpand ymm1, ymm1, ymmword ptr [rip + 0x1e7d8] # 0x140024480
140005ca8  vpcmpeqb ymm1, ymm1, ymmword ptr [rip + 0x1e7f0] # 0x1400244a0
140005cb0  vpand ymm0, ymm0, ymm1
140005cb4  vpmovmskb ecx, ymm0
140005cb8  popcnt ecx, ecx
140005cbc  add rax, rcx
140005cbf  add rsp, 0x28
140005cc3  pop rdi
140005cc4  pop rsi
140005cc5  vzeroupper
140005cc8  ret
140005cc9  mov r10, rdi
140005ccc  lea r9, [rip + 0x1e85d] # 0x140024530
140005cd3  mov rcx, r10
140005cd6  mov rdx, r11
140005cd9  vzeroupper
140005cdc  call 0x140023c40 <.text+0x22c40>
140005ce1  ud2
140005ce3  lea r9, [rip + 0x1e85e] # 0x140024548
140005cea  xor ecx, ecx
140005cec  call 0x140023c40 <.text+0x22c40>
140005cf1  ud2
