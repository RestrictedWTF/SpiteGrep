1400054e0  push rsi
1400054e1  push rdi
1400054e2  sub rsp, 0x28
1400054e6  mov eax, edx
1400054e8  movsxd rdx, edx
1400054eb  lea r8, [rdx + 0x1]
1400054ef  cmp edx, -0x1
1400054f2  je 0x140005643 <.text+0x4643>
1400054f8  cmp eax, 0x20
1400054fb  jae 0x140005509 <.text+0x4509>
1400054fd  xor eax, eax
1400054ff  add rsp, 0x28
140005503  pop rdi
140005504  pop rsi
140005505  vzeroupper
140005508  ret
140005509  add rdx, -0x20
14000550d  mov r9, rdx
140005510  shr r9, 0x5
140005514  je 0x1400055d1 <.text+0x45d1>
14000551a  inc r9
14000551d  and r9, -0x2
140005521  xor edi, edi
140005523  vpbroadcastd ymm0, dword ptr [rip + 0x1ef94] # 0x1400244c0
14000552c  vpbroadcastd ymm1, dword ptr [rip + 0x1ef8f] # 0x1400244c4
140005535  vpbroadcastd ymm2, dword ptr [rip + 0x1ef8a] # 0x1400244c8
14000553e  xor eax, eax
140005540  xor esi, esi
140005542  nop word ptr cs:[rax + rax]
140005550  lea r11, [rdi + 0x21]
140005554  cmp r11, r8
140005557  ja 0x140005629 <.text+0x4629>
14000555d  lea r10, [rdi + 0x20]
140005561  lea r11, [rdi + 0x41]
140005565  cmp r10, -0x22
140005569  ja 0x14000562c <.text+0x462c>
14000556f  cmp r11, r8
140005572  ja 0x14000562c <.text+0x462c>
140005578  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi]
14000557d  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x1]
140005583  vpcmpeqb ymm4, ymm4, ymm2
140005587  vpand ymm3, ymm3, ymm4
14000558b  vpmovmskb r10d, ymm3
14000558f  popcnt r10d, r10d
140005594  mov r11, rax
140005597  add r11, r10
14000559a  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi + 0x20]
1400055a0  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x21]
1400055a6  add rsi, 0x2
1400055aa  vpcmpeqb ymm4, ymm4, ymm2
1400055ae  vpand ymm3, ymm3, ymm4
1400055b2  vpmovmskb eax, ymm3
1400055b6  popcnt eax, eax
1400055ba  add rax, r11
1400055bd  add rdi, 0x40
1400055c1  cmp r9, rsi
1400055c4  jne 0x140005550 <.text+0x4550>
1400055c6  test dl, 0x20
1400055c9  jne 0x1400054ff <.text+0x44ff>
1400055cf  jmp 0x1400055d5 <.text+0x45d5>
1400055d1  xor eax, eax
1400055d3  xor esi, esi
1400055d5  mov r10, rsi
1400055d8  shl r10, 0x5
1400055dc  lea r11, [r10 + 0x21]
1400055e0  cmp r10, -0x22
1400055e4  ja 0x14000562c <.text+0x462c>
1400055e6  cmp r11, r8
1400055e9  ja 0x14000562c <.text+0x462c>
1400055eb  vmovdqu ymm0, ymmword ptr [rcx + r10]
1400055f1  vmovdqu ymm1, ymmword ptr [rcx + r10 + 0x1]
1400055f8  vpcmpeqb ymm0, ymm0, ymmword ptr [rip + 0x1ee60] # 0x140024460
140005600  vpand ymm1, ymm1, ymmword ptr [rip + 0x1ee78] # 0x140024480
140005608  vpcmpeqb ymm1, ymm1, ymmword ptr [rip + 0x1ee90] # 0x1400244a0
140005610  vpand ymm0, ymm0, ymm1
140005614  vpmovmskb ecx, ymm0
140005618  popcnt ecx, ecx
14000561c  add rax, rcx
14000561f  add rsp, 0x28
140005623  pop rdi
140005624  pop rsi
140005625  vzeroupper
140005628  ret
140005629  mov r10, rdi
14000562c  lea r9, [rip + 0x1eefd] # 0x140024530
140005633  mov rcx, r10
140005636  mov rdx, r11
140005639  vzeroupper
14000563c  call 0x140023780 <.text+0x22780>
140005641  ud2
140005643  lea r9, [rip + 0x1eefe] # 0x140024548
14000564a  xor ecx, ecx
14000564c  call 0x140023780 <.text+0x22780>
140005651  ud2
