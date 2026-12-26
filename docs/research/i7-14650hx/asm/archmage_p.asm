1400043d0  push rsi
1400043d1  push rdi
1400043d2  sub rsp, 0x28
1400043d6  mov eax, edx
1400043d8  movsxd rdx, edx
1400043db  lea r8, [rdx + 0x1]
1400043df  cmp edx, -0x1
1400043e2  je 0x140004533 <.text+0x3533>
1400043e8  cmp eax, 0x20
1400043eb  jae 0x1400043f9 <.text+0x33f9>
1400043ed  xor eax, eax
1400043ef  add rsp, 0x28
1400043f3  pop rdi
1400043f4  pop rsi
1400043f5  vzeroupper
1400043f8  ret
1400043f9  add rdx, -0x20
1400043fd  mov r9, rdx
140004400  shr r9, 0x5
140004404  je 0x1400044c1 <.text+0x34c1>
14000440a  inc r9
14000440d  and r9, -0x2
140004411  xor edi, edi
140004413  vpbroadcastd ymm0, dword ptr [rip + 0x200a4] # 0x1400244c0
14000441c  vpbroadcastd ymm1, dword ptr [rip + 0x2009f] # 0x1400244c4
140004425  vpbroadcastd ymm2, dword ptr [rip + 0x2009a] # 0x1400244c8
14000442e  xor eax, eax
140004430  xor esi, esi
140004432  nop word ptr cs:[rax + rax]
140004440  lea r11, [rdi + 0x21]
140004444  cmp r11, r8
140004447  ja 0x140004519 <.text+0x3519>
14000444d  lea r10, [rdi + 0x20]
140004451  lea r11, [rdi + 0x41]
140004455  cmp r10, -0x22
140004459  ja 0x14000451c <.text+0x351c>
14000445f  cmp r11, r8
140004462  ja 0x14000451c <.text+0x351c>
140004468  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi]
14000446d  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x1]
140004473  vpcmpeqb ymm4, ymm4, ymm2
140004477  vpand ymm3, ymm3, ymm4
14000447b  vpmovmskb r10d, ymm3
14000447f  popcnt r10d, r10d
140004484  mov r11, rax
140004487  add r11, r10
14000448a  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi + 0x20]
140004490  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x21]
140004496  add rsi, 0x2
14000449a  vpcmpeqb ymm4, ymm4, ymm2
14000449e  vpand ymm3, ymm3, ymm4
1400044a2  vpmovmskb eax, ymm3
1400044a6  popcnt eax, eax
1400044aa  add rax, r11
1400044ad  add rdi, 0x40
1400044b1  cmp r9, rsi
1400044b4  jne 0x140004440 <.text+0x3440>
1400044b6  test dl, 0x20
1400044b9  jne 0x1400043ef <.text+0x33ef>
1400044bf  jmp 0x1400044c5 <.text+0x34c5>
1400044c1  xor eax, eax
1400044c3  xor esi, esi
1400044c5  mov r10, rsi
1400044c8  shl r10, 0x5
1400044cc  lea r11, [r10 + 0x21]
1400044d0  cmp r10, -0x22
1400044d4  ja 0x14000451c <.text+0x351c>
1400044d6  cmp r11, r8
1400044d9  ja 0x14000451c <.text+0x351c>
1400044db  vmovdqu ymm0, ymmword ptr [rcx + r10]
1400044e1  vmovdqu ymm1, ymmword ptr [rcx + r10 + 0x1]
1400044e8  vpcmpeqb ymm0, ymm0, ymmword ptr [rip + 0x1ff70] # 0x140024460
1400044f0  vpand ymm1, ymm1, ymmword ptr [rip + 0x1ff88] # 0x140024480
1400044f8  vpcmpeqb ymm1, ymm1, ymmword ptr [rip + 0x1ffa0] # 0x1400244a0
140004500  vpand ymm0, ymm0, ymm1
140004504  vpmovmskb ecx, ymm0
140004508  popcnt ecx, ecx
14000450c  add rax, rcx
14000450f  add rsp, 0x28
140004513  pop rdi
140004514  pop rsi
140004515  vzeroupper
140004518  ret
140004519  mov r10, rdi
14000451c  lea r9, [rip + 0x2000d] # 0x140024530
140004523  mov rcx, r10
140004526  mov rdx, r11
140004529  vzeroupper
14000452c  call 0x140023780 <.text+0x22780>
140004531  ud2
140004533  lea r9, [rip + 0x2000e] # 0x140024548
14000453a  xor ecx, ecx
14000453c  call 0x140023780 <.text+0x22780>
140004541  ud2
