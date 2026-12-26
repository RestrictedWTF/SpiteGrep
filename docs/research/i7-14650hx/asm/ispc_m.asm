140008880  push rsi
140008881  push rdi
140008882  test edx, edx
140008884  jle 0x1400089c8 <.text+0x79c8>
14000888a  lea eax, [rdx - 0x1]
14000888d  shr eax, 0x5
140008890  cmp edx, 0x61
140008893  jae 0x14000889c <.text+0x789c>
140008895  xor edx, edx
140008897  jmp 0x140008971 <.text+0x7971>
14000889c  lea r9d, [rax + 0x1]
1400088a0  lea r10d, [8*rax + 0x8]
1400088a8  and r10d, -0x20
1400088ac  xor edx, edx
1400088ae  vpbroadcastd ymm0, dword ptr [rip + 0x1bb55] # 0x14002440c
1400088b7  vpbroadcastd ymm1, dword ptr [rip + 0x1bb48] # 0x140024408
1400088c0  xor r11d, r11d
1400088c3  nop word ptr cs:[rax + rax]
1400088d0  vmovdqu ymm2, ymmword ptr [rcx + 4*r11]
1400088d6  vpcmpeqb ymm3, ymm2, ymm0
1400088da  vpmovmskb esi, ymm3
1400088de  vpcmpeqb ymm2, ymm2, ymm1
1400088e2  vpmovmskb edi, ymm2
1400088e6  shl rdi, 0x20
1400088ea  or rdi, rsi
1400088ed  mov qword ptr [r8 + r11], rdi
1400088f1  vmovdqu ymm2, ymmword ptr [rcx + 4*r11 + 0x20]
1400088f8  vpcmpeqb ymm3, ymm2, ymm0
1400088fc  vpmovmskb esi, ymm3
140008900  vpcmpeqb ymm2, ymm2, ymm1
140008904  vpmovmskb edi, ymm2
140008908  shl rdi, 0x20
14000890c  or rdi, rsi
14000890f  mov qword ptr [r8 + r11 + 0x8], rdi
140008914  vmovdqu ymm2, ymmword ptr [rcx + 4*r11 + 0x40]
14000891b  vpcmpeqb ymm3, ymm2, ymm0
14000891f  vpmovmskb esi, ymm3
140008923  vpcmpeqb ymm2, ymm2, ymm1
140008927  vpmovmskb edi, ymm2
14000892b  shl rdi, 0x20
14000892f  or rdi, rsi
140008932  mov qword ptr [r8 + r11 + 0x10], rdi
140008937  vmovdqu ymm2, ymmword ptr [rcx + 4*r11 + 0x60]
14000893e  vpcmpeqb ymm3, ymm2, ymm0
140008942  vpmovmskb esi, ymm3
140008946  vpcmpeqb ymm2, ymm2, ymm1
14000894a  vpmovmskb edi, ymm2
14000894e  shl rdi, 0x20
140008952  or rdi, rsi
140008955  mov qword ptr [r8 + r11 + 0x18], rdi
14000895a  sub rdx, -0x80
14000895e  add r11, 0x20
140008962  cmp r10d, r11d
140008965  jne 0x1400088d0 <.text+0x78d0>
14000896b  test r9b, 0x3
14000896f  je 0x1400089c8 <.text+0x79c8>
140008971  add rcx, rdx
140008974  shr rdx, 0x2
140008978  add r8, rdx
14000897b  inc al
14000897d  movzx eax, al
140008980  and eax, 0x3
140008983  shl eax, 0x3
140008986  xor edx, edx
140008988  vpbroadcastd ymm0, dword ptr [rip + 0x1ba7b] # 0x14002440c
140008991  vpbroadcastd ymm1, dword ptr [rip + 0x1ba6e] # 0x140024408
14000899a  nop word ptr [rax + rax]
1400089a0  vmovdqu ymm2, ymmword ptr [rcx + 4*rdx]
1400089a5  vpcmpeqb ymm3, ymm2, ymm0
1400089a9  vpmovmskb r9d, ymm3
1400089ad  vpcmpeqb ymm2, ymm2, ymm1
1400089b1  vpmovmskb r10d, ymm2
1400089b5  shl r10, 0x20
1400089b9  or r10, r9
1400089bc  mov qword ptr [r8 + rdx], r10
1400089c0  add rdx, 0x8
1400089c4  cmp eax, edx
1400089c6  jne 0x1400089a0 <.text+0x79a0>
1400089c8  xor eax, eax
1400089ca  pop rdi
1400089cb  pop rsi
1400089cc  vzeroupper
1400089cf  ret
