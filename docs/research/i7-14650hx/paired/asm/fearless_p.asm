1400053b0  push rsi
1400053b1  push rdi
1400053b2  sub rsp, 0x28
1400053b6  mov eax, edx
1400053b8  movsxd rdx, edx
1400053bb  lea r8, [rdx + 0x1]
1400053bf  cmp edx, -0x1
1400053c2  je 0x140005513 <.text+0x4513>
1400053c8  cmp eax, 0x20
1400053cb  jae 0x1400053d9 <.text+0x43d9>
1400053cd  xor eax, eax
1400053cf  add rsp, 0x28
1400053d3  pop rdi
1400053d4  pop rsi
1400053d5  vzeroupper
1400053d8  ret
1400053d9  add rdx, -0x20
1400053dd  mov r9, rdx
1400053e0  shr r9, 0x5
1400053e4  je 0x1400054a1 <.text+0x44a1>
1400053ea  inc r9
1400053ed  and r9, -0x2
1400053f1  xor edi, edi
1400053f3  vpbroadcastd ymm0, dword ptr [rip + 0x1f0c4] # 0x1400244c0
1400053fc  vpbroadcastd ymm1, dword ptr [rip + 0x1f0bf] # 0x1400244c4
140005405  vpbroadcastd ymm2, dword ptr [rip + 0x1f0ba] # 0x1400244c8
14000540e  xor eax, eax
140005410  xor esi, esi
140005412  nop word ptr cs:[rax + rax]
140005420  lea r11, [rdi + 0x21]
140005424  cmp r11, r8
140005427  ja 0x1400054f9 <.text+0x44f9>
14000542d  lea r10, [rdi + 0x20]
140005431  lea r11, [rdi + 0x41]
140005435  cmp r10, -0x22
140005439  ja 0x1400054fc <.text+0x44fc>
14000543f  cmp r11, r8
140005442  ja 0x1400054fc <.text+0x44fc>
140005448  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi]
14000544d  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x1]
140005453  vpcmpeqb ymm4, ymm4, ymm2
140005457  vpand ymm3, ymm3, ymm4
14000545b  vpmovmskb r10d, ymm3
14000545f  popcnt r10d, r10d
140005464  mov r11, rax
140005467  add r11, r10
14000546a  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi + 0x20]
140005470  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x21]
140005476  add rsi, 0x2
14000547a  vpcmpeqb ymm4, ymm4, ymm2
14000547e  vpand ymm3, ymm3, ymm4
140005482  vpmovmskb eax, ymm3
140005486  popcnt eax, eax
14000548a  add rax, r11
14000548d  add rdi, 0x40
140005491  cmp r9, rsi
140005494  jne 0x140005420 <.text+0x4420>
140005496  test dl, 0x20
140005499  jne 0x1400053cf <.text+0x43cf>
14000549f  jmp 0x1400054a5 <.text+0x44a5>
1400054a1  xor eax, eax
1400054a3  xor esi, esi
1400054a5  mov r10, rsi
1400054a8  shl r10, 0x5
1400054ac  lea r11, [r10 + 0x21]
1400054b0  cmp r10, -0x22
1400054b4  ja 0x1400054fc <.text+0x44fc>
1400054b6  cmp r11, r8
1400054b9  ja 0x1400054fc <.text+0x44fc>
1400054bb  vmovdqu ymm0, ymmword ptr [rcx + r10]
1400054c1  vmovdqu ymm1, ymmword ptr [rcx + r10 + 0x1]
1400054c8  vpcmpeqb ymm0, ymm0, ymmword ptr [rip + 0x1ef90] # 0x140024460
1400054d0  vpand ymm1, ymm1, ymmword ptr [rip + 0x1efa8] # 0x140024480
1400054d8  vpcmpeqb ymm1, ymm1, ymmword ptr [rip + 0x1efc0] # 0x1400244a0
1400054e0  vpand ymm0, ymm0, ymm1
1400054e4  vpmovmskb ecx, ymm0
1400054e8  popcnt ecx, ecx
1400054ec  add rax, rcx
1400054ef  add rsp, 0x28
1400054f3  pop rdi
1400054f4  pop rsi
1400054f5  vzeroupper
1400054f8  ret
1400054f9  mov r10, rdi
1400054fc  lea r9, [rip + 0x1f02d] # 0x140024530
140005503  mov rcx, r10
140005506  mov rdx, r11
140005509  vzeroupper
14000550c  call 0x140023c40 <.text+0x22c40>
140005511  ud2
140005513  lea r9, [rip + 0x1f02e] # 0x140024548
14000551a  xor ecx, ecx
14000551c  call 0x140023c40 <.text+0x22c40>
140005521  ud2
