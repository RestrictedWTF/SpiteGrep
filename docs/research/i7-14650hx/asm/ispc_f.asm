1400085a0  push rsi
1400085a1  push rdi
1400085a2  push rbp
1400085a3  push rbx
1400085a4  sub rsp, 0x18
1400085a8  vmovdqa xmmword ptr [rsp], xmm6
1400085ad  test edx, edx
1400085af  jle 0x1400085ca <.text+0x75ca>
1400085b1  lea r8d, [rdx - 0x1]
1400085b5  shr r8d, 0x5
1400085b9  cmp edx, 0x61
1400085bc  jae 0x1400085d1 <.text+0x75d1>
1400085be  xor r9d, r9d
1400085c1  xor edx, edx
1400085c3  xor eax, eax
1400085c5  jmp 0x1400086af <.text+0x76af>
1400085ca  xor eax, eax
1400085cc  jmp 0x140008719 <.text+0x7719>
1400085d1  lea r10d, [r8 + 0x1]
1400085d5  mov r11d, r10d
1400085d8  and r11d, -0x4
1400085dc  xor r9d, r9d
1400085df  vpbroadcastd ymm0, dword ptr [rip + 0x1be24] # 0x14002440c
1400085e8  vpbroadcastd ymm1, dword ptr [rip + 0x1be17] # 0x140024408
1400085f1  xor edx, edx
1400085f3  xor eax, eax
1400085f5  nop word ptr cs:[rax + rax]
140008600  vmovdqu ymm3, ymmword ptr [rcx + r9]
140008606  vmovdqu ymm4, ymmword ptr [rcx + r9 + 0x20]
14000860d  vmovdqu ymm5, ymmword ptr [rcx + r9 + 0x40]
140008614  vmovdqu ymm2, ymmword ptr [rcx + r9 + 0x60]
14000861b  vpcmpeqb ymm6, ymm3, ymm0
14000861f  vpmovmskb esi, ymm6
140008623  vpcmpeqb ymm3, ymm3, ymm1
140008627  vpmovmskb edi, ymm3
14000862b  popcnt esi, esi
14000862f  add rdx, rsi
140008632  xor esi, esi
140008634  popcnt esi, edi
140008638  add rax, rsi
14000863b  vpcmpeqb ymm3, ymm4, ymm0
14000863f  vpmovmskb esi, ymm3
140008643  vpcmpeqb ymm3, ymm4, ymm1
140008647  vpmovmskb edi, ymm3
14000864b  popcnt esi, esi
14000864f  popcnt edi, edi
140008653  vpcmpeqb ymm3, ymm5, ymm0
140008657  vpmovmskb ebx, ymm3
14000865b  vpcmpeqb ymm3, ymm5, ymm1
14000865f  vpmovmskb ebp, ymm3
140008663  popcnt ebx, ebx
140008667  add rbx, rsi
14000866a  add rbx, rdx
14000866d  xor esi, esi
14000866f  popcnt esi, ebp
140008673  add rsi, rdi
140008676  add rsi, rax
140008679  vpcmpeqb ymm3, ymm2, ymm0
14000867d  vpmovmskb eax, ymm3
140008681  vpcmpeqb ymm2, ymm2, ymm1
140008685  vpmovmskb edi, ymm2
140008689  xor edx, edx
14000868b  popcnt edx, eax
14000868f  add rdx, rbx
140008692  xor eax, eax
140008694  popcnt eax, edi
140008698  add rax, rsi
14000869b  sub r9, -0x80
14000869f  add r11d, -0x4
1400086a3  jne 0x140008600 <.text+0x7600>
1400086a9  test r10b, 0x3
1400086ad  je 0x140008712 <.text+0x7712>
1400086af  add rcx, r9
1400086b2  inc r8b
1400086b5  movzx r8d, r8b
1400086b9  and r8d, 0x3
1400086bd  shl r8d, 0x5
1400086c1  xor r9d, r9d
1400086c4  vpbroadcastd ymm0, dword ptr [rip + 0x1bd3f] # 0x14002440c
1400086cd  vpbroadcastd ymm1, dword ptr [rip + 0x1bd32] # 0x140024408
1400086d6  nop word ptr cs:[rax + rax]
1400086e0  vmovdqu ymm2, ymmword ptr [rcx + r9]
1400086e6  vpcmpeqb ymm3, ymm2, ymm0
1400086ea  vpmovmskb r10d, ymm3
1400086ee  vpcmpeqb ymm2, ymm2, ymm1
1400086f2  vpmovmskb r11d, ymm2
1400086f6  popcnt r10d, r10d
1400086fb  add rdx, r10
1400086fe  xor r10d, r10d
140008701  popcnt r10d, r11d
140008706  add rax, r10
140008709  add r9, 0x20
14000870d  cmp r8d, r9d
140008710  jne 0x1400086e0 <.text+0x76e0>
140008712  shl rax, 0x20
140008716  or rax, rdx
140008719  vmovaps xmm6, xmmword ptr [rsp]
14000871e  add rsp, 0x18
140008722  pop rbx
140008723  pop rbp
140008724  pop rdi
140008725  pop rsi
140008726  vzeroupper
140008729  ret
14000872a  nop word ptr [rax + rax]
