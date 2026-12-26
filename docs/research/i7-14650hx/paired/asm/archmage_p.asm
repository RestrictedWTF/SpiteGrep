140004770  push rsi
140004771  push rdi
140004772  sub rsp, 0x28
140004776  mov eax, edx
140004778  movsxd rdx, edx
14000477b  lea r8, [rdx + 0x1]
14000477f  cmp edx, -0x1
140004782  je 0x1400048d3 <.text+0x38d3>
140004788  cmp eax, 0x20
14000478b  jae 0x140004799 <.text+0x3799>
14000478d  xor eax, eax
14000478f  add rsp, 0x28
140004793  pop rdi
140004794  pop rsi
140004795  vzeroupper
140004798  ret
140004799  add rdx, -0x20
14000479d  mov r9, rdx
1400047a0  shr r9, 0x5
1400047a4  je 0x140004861 <.text+0x3861>
1400047aa  inc r9
1400047ad  and r9, -0x2
1400047b1  xor edi, edi
1400047b3  vpbroadcastd ymm0, dword ptr [rip + 0x1fd04] # 0x1400244c0
1400047bc  vpbroadcastd ymm1, dword ptr [rip + 0x1fcff] # 0x1400244c4
1400047c5  vpbroadcastd ymm2, dword ptr [rip + 0x1fcfa] # 0x1400244c8
1400047ce  xor eax, eax
1400047d0  xor esi, esi
1400047d2  nop word ptr cs:[rax + rax]
1400047e0  lea r11, [rdi + 0x21]
1400047e4  cmp r11, r8
1400047e7  ja 0x1400048b9 <.text+0x38b9>
1400047ed  lea r10, [rdi + 0x20]
1400047f1  lea r11, [rdi + 0x41]
1400047f5  cmp r10, -0x22
1400047f9  ja 0x1400048bc <.text+0x38bc>
1400047ff  cmp r11, r8
140004802  ja 0x1400048bc <.text+0x38bc>
140004808  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi]
14000480d  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x1]
140004813  vpcmpeqb ymm4, ymm4, ymm2
140004817  vpand ymm3, ymm3, ymm4
14000481b  vpmovmskb r10d, ymm3
14000481f  popcnt r10d, r10d
140004824  mov r11, rax
140004827  add r11, r10
14000482a  vpcmpeqb ymm3, ymm0, ymmword ptr [rcx + rdi + 0x20]
140004830  vpand ymm4, ymm1, ymmword ptr [rcx + rdi + 0x21]
140004836  add rsi, 0x2
14000483a  vpcmpeqb ymm4, ymm4, ymm2
14000483e  vpand ymm3, ymm3, ymm4
140004842  vpmovmskb eax, ymm3
140004846  popcnt eax, eax
14000484a  add rax, r11
14000484d  add rdi, 0x40
140004851  cmp r9, rsi
140004854  jne 0x1400047e0 <.text+0x37e0>
140004856  test dl, 0x20
140004859  jne 0x14000478f <.text+0x378f>
14000485f  jmp 0x140004865 <.text+0x3865>
140004861  xor eax, eax
140004863  xor esi, esi
140004865  mov r10, rsi
140004868  shl r10, 0x5
14000486c  lea r11, [r10 + 0x21]
140004870  cmp r10, -0x22
140004874  ja 0x1400048bc <.text+0x38bc>
140004876  cmp r11, r8
140004879  ja 0x1400048bc <.text+0x38bc>
14000487b  vmovdqu ymm0, ymmword ptr [rcx + r10]
140004881  vmovdqu ymm1, ymmword ptr [rcx + r10 + 0x1]
140004888  vpcmpeqb ymm0, ymm0, ymmword ptr [rip + 0x1fbd0] # 0x140024460
140004890  vpand ymm1, ymm1, ymmword ptr [rip + 0x1fbe8] # 0x140024480
140004898  vpcmpeqb ymm1, ymm1, ymmword ptr [rip + 0x1fc00] # 0x1400244a0
1400048a0  vpand ymm0, ymm0, ymm1
1400048a4  vpmovmskb ecx, ymm0
1400048a8  popcnt ecx, ecx
1400048ac  add rax, rcx
1400048af  add rsp, 0x28
1400048b3  pop rdi
1400048b4  pop rsi
1400048b5  vzeroupper
1400048b8  ret
1400048b9  mov r10, rdi
1400048bc  lea r9, [rip + 0x1fc6d] # 0x140024530
1400048c3  mov rcx, r10
1400048c6  mov rdx, r11
1400048c9  vzeroupper
1400048cc  call 0x140023c40 <.text+0x22c40>
1400048d1  ud2
1400048d3  lea r9, [rip + 0x1fc6e] # 0x140024548
1400048da  xor ecx, ecx
1400048dc  call 0x140023c40 <.text+0x22c40>
1400048e1  ud2
