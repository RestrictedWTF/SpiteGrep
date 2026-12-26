1400064a0  push rsi
1400064a1  push rdi
1400064a2  push rbx
1400064a3  sub rsp, 0x10
1400064a7  vmovdqa xmmword ptr [rsp], xmm6
1400064ac  test edx, edx
1400064ae  jle 0x1400064d5 <.text+0x54d5>
1400064b0  mov r10d, edx
1400064b3  dec r10
1400064b6  shr r10, 0x5
1400064ba  inc r10
1400064bd  mov r8d, r10d
1400064c0  and r8d, 0x3
1400064c4  cmp edx, 0x61
1400064c7  jae 0x1400064dc <.text+0x54dc>
1400064c9  xor r9d, r9d
1400064cc  xor edx, edx
1400064ce  xor eax, eax
1400064d0  jmp 0x1400065b4 <.text+0x55b4>
1400064d5  xor eax, eax
1400064d7  jmp 0x140006609 <.text+0x5609>
1400064dc  and r10, -0x4
1400064e0  xor r9d, r9d
1400064e3  vpbroadcastd ymm0, dword ptr [rip + 0x1df20] # 0x14002440c
1400064ec  vpbroadcastd ymm1, dword ptr [rip + 0x1df13] # 0x140024408
1400064f5  xor edx, edx
1400064f7  xor eax, eax
1400064f9  nop dword ptr [rax]
140006500  vmovdqu ymm3, ymmword ptr [rcx + r9]
140006506  vmovdqu ymm4, ymmword ptr [rcx + r9 + 0x20]
14000650d  vmovdqu ymm5, ymmword ptr [rcx + r9 + 0x40]
140006514  vmovdqu ymm2, ymmword ptr [rcx + r9 + 0x60]
14000651b  vpcmpeqb ymm6, ymm3, ymm0
14000651f  vpmovmskb r11d, ymm6
140006523  vpcmpeqb ymm3, ymm3, ymm1
140006527  vpmovmskb esi, ymm3
14000652b  popcnt r11d, r11d
140006530  add rdx, r11
140006533  xor r11d, r11d
140006536  popcnt r11d, esi
14000653b  add rax, r11
14000653e  vpcmpeqb ymm3, ymm4, ymm0
140006542  vpmovmskb r11d, ymm3
140006546  vpcmpeqb ymm3, ymm4, ymm1
14000654a  vpmovmskb esi, ymm3
14000654e  popcnt r11d, r11d
140006553  popcnt esi, esi
140006557  vpcmpeqb ymm3, ymm5, ymm0
14000655b  vpmovmskb edi, ymm3
14000655f  vpcmpeqb ymm3, ymm5, ymm1
140006563  vpmovmskb ebx, ymm3
140006567  popcnt edi, edi
14000656b  add rdi, r11
14000656e  add rdi, rdx
140006571  xor r11d, r11d
140006574  popcnt r11d, ebx
140006579  add r11, rsi
14000657c  add r11, rax
14000657f  vpcmpeqb ymm3, ymm2, ymm0
140006583  vpmovmskb eax, ymm3
140006587  vpcmpeqb ymm2, ymm2, ymm1
14000658b  vpmovmskb esi, ymm2
14000658f  xor edx, edx
140006591  popcnt edx, eax
140006595  add rdx, rdi
140006598  xor eax, eax
14000659a  popcnt eax, esi
14000659e  add rax, r11
1400065a1  sub r9, -0x80
1400065a5  add r10, -0x4
1400065a9  jne 0x140006500 <.text+0x5500>
1400065af  test r8, r8
1400065b2  je 0x140006602 <.text+0x5602>
1400065b4  add rcx, r9
1400065b7  shl r8d, 0x5
1400065bb  xor r9d, r9d
1400065be  vpbroadcastd ymm0, dword ptr [rip + 0x1de45] # 0x14002440c
1400065c7  vpbroadcastd ymm1, dword ptr [rip + 0x1de38] # 0x140024408
1400065d0  vmovdqu ymm2, ymmword ptr [rcx + r9]
1400065d6  vpcmpeqb ymm3, ymm2, ymm0
1400065da  vpmovmskb r10d, ymm3
1400065de  vpcmpeqb ymm2, ymm2, ymm1
1400065e2  vpmovmskb r11d, ymm2
1400065e6  popcnt r10d, r10d
1400065eb  add rdx, r10
1400065ee  xor r10d, r10d
1400065f1  popcnt r10d, r11d
1400065f6  add rax, r10
1400065f9  add r9, 0x20
1400065fd  cmp r8, r9
140006600  jne 0x1400065d0 <.text+0x55d0>
140006602  shl rax, 0x20
140006606  or rax, rdx
140006609  vmovaps xmm6, xmmword ptr [rsp]
14000660e  add rsp, 0x10
140006612  pop rbx
140006613  pop rdi
140006614  pop rsi
140006615  vzeroupper
140006618  ret
140006619  nop dword ptr [rax]
