140008dc0  push rsi
140008dc1  push rdi
140008dc2  push rbp
140008dc3  push rbx
140008dc4  sub rsp, 0x18
140008dc8  vmovdqa xmmword ptr [rsp], xmm6
140008dcd  test edx, edx
140008dcf  jle 0x140008dea <.text+0x7dea>
140008dd1  lea r8d, [rdx - 0x1]
140008dd5  shr r8d, 0x5
140008dd9  cmp edx, 0x61
140008ddc  jae 0x140008df1 <.text+0x7df1>
140008dde  xor r9d, r9d
140008de1  xor edx, edx
140008de3  xor eax, eax
140008de5  jmp 0x140008ecf <.text+0x7ecf>
140008dea  xor eax, eax
140008dec  jmp 0x140008f39 <.text+0x7f39>
140008df1  lea r10d, [r8 + 0x1]
140008df5  mov r11d, r10d
140008df8  and r11d, -0x4
140008dfc  xor r9d, r9d
140008dff  vpbroadcastd ymm0, dword ptr [rip + 0x1b604] # 0x14002440c
140008e08  vpbroadcastd ymm1, dword ptr [rip + 0x1b5f7] # 0x140024408
140008e11  xor edx, edx
140008e13  xor eax, eax
140008e15  nop word ptr cs:[rax + rax]
140008e20  vmovdqu ymm3, ymmword ptr [rcx + r9]
140008e26  vmovdqu ymm4, ymmword ptr [rcx + r9 + 0x20]
140008e2d  vmovdqu ymm5, ymmword ptr [rcx + r9 + 0x40]
140008e34  vmovdqu ymm2, ymmword ptr [rcx + r9 + 0x60]
140008e3b  vpcmpeqb ymm6, ymm3, ymm0
140008e3f  vpmovmskb esi, ymm6
140008e43  vpcmpeqb ymm3, ymm3, ymm1
140008e47  vpmovmskb edi, ymm3
140008e4b  popcnt esi, esi
140008e4f  add rdx, rsi
140008e52  xor esi, esi
140008e54  popcnt esi, edi
140008e58  add rax, rsi
140008e5b  vpcmpeqb ymm3, ymm4, ymm0
140008e5f  vpmovmskb esi, ymm3
140008e63  vpcmpeqb ymm3, ymm4, ymm1
140008e67  vpmovmskb edi, ymm3
140008e6b  popcnt esi, esi
140008e6f  popcnt edi, edi
140008e73  vpcmpeqb ymm3, ymm5, ymm0
140008e77  vpmovmskb ebx, ymm3
140008e7b  vpcmpeqb ymm3, ymm5, ymm1
140008e7f  vpmovmskb ebp, ymm3
140008e83  popcnt ebx, ebx
140008e87  add rbx, rsi
140008e8a  add rbx, rdx
140008e8d  xor esi, esi
140008e8f  popcnt esi, ebp
140008e93  add rsi, rdi
140008e96  add rsi, rax
140008e99  vpcmpeqb ymm3, ymm2, ymm0
140008e9d  vpmovmskb eax, ymm3
140008ea1  vpcmpeqb ymm2, ymm2, ymm1
140008ea5  vpmovmskb edi, ymm2
140008ea9  xor edx, edx
140008eab  popcnt edx, eax
140008eaf  add rdx, rbx
140008eb2  xor eax, eax
140008eb4  popcnt eax, edi
140008eb8  add rax, rsi
140008ebb  sub r9, -0x80
140008ebf  add r11d, -0x4
140008ec3  jne 0x140008e20 <.text+0x7e20>
140008ec9  test r10b, 0x3
140008ecd  je 0x140008f32 <.text+0x7f32>
140008ecf  add rcx, r9
140008ed2  inc r8b
140008ed5  movzx r8d, r8b
140008ed9  and r8d, 0x3
140008edd  shl r8d, 0x5
140008ee1  xor r9d, r9d
140008ee4  vpbroadcastd ymm0, dword ptr [rip + 0x1b51f] # 0x14002440c
140008eed  vpbroadcastd ymm1, dword ptr [rip + 0x1b512] # 0x140024408
140008ef6  nop word ptr cs:[rax + rax]
140008f00  vmovdqu ymm2, ymmword ptr [rcx + r9]
140008f06  vpcmpeqb ymm3, ymm2, ymm0
140008f0a  vpmovmskb r10d, ymm3
140008f0e  vpcmpeqb ymm2, ymm2, ymm1
140008f12  vpmovmskb r11d, ymm2
140008f16  popcnt r10d, r10d
140008f1b  add rdx, r10
140008f1e  xor r10d, r10d
140008f21  popcnt r10d, r11d
140008f26  add rax, r10
140008f29  add r9, 0x20
140008f2d  cmp r8d, r9d
140008f30  jne 0x140008f00 <.text+0x7f00>
140008f32  shl rax, 0x20
140008f36  or rax, rdx
140008f39  vmovaps xmm6, xmmword ptr [rsp]
140008f3e  add rsp, 0x18
140008f42  pop rbx
140008f43  pop rbp
140008f44  pop rdi
140008f45  pop rsi
140008f46  vzeroupper
140008f49  ret
140008f4a  nop word ptr [rax + rax]
