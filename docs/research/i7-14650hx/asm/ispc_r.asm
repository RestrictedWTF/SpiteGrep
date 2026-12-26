140008460  push rsi
140008461  push rdi
140008462  test edx, edx
140008464  jle 0x14000847f <.text+0x747f>
140008466  lea r8d, [rdx - 0x1]
14000846a  shr r8d, 0x5
14000846e  cmp edx, 0xe1
140008474  jae 0x140008484 <.text+0x7484>
140008476  xor edx, edx
140008478  xor eax, eax
14000847a  jmp 0x140008553 <.text+0x7553>
14000847f  xor eax, eax
140008481  pop rdi
140008482  pop rsi
140008483  ret
140008484  lea r9d, [r8 + 0x1]
140008488  mov r10d, r9d
14000848b  and r10d, -0x8
14000848f  xor edx, edx
140008491  vpbroadcastd ymm0, dword ptr [rip + 0x1bf72] # 0x14002440c
14000849a  xor eax, eax
14000849c  nop dword ptr [rax]
1400084a0  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx]
1400084a5  vpmovmskb r11d, ymm1
1400084a9  popcnt r11d, r11d
1400084ae  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x20]
1400084b4  add rax, r11
1400084b7  vpmovmskb r11d, ymm1
1400084bb  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x40]
1400084c1  popcnt r11d, r11d
1400084c6  vpmovmskb esi, ymm1
1400084ca  popcnt esi, esi
1400084ce  add rsi, r11
1400084d1  add rsi, rax
1400084d4  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x60]
1400084da  vpmovmskb eax, ymm1
1400084de  popcnt eax, eax
1400084e2  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0x80]
1400084eb  vpmovmskb r11d, ymm1
1400084ef  popcnt r11d, r11d
1400084f4  add r11, rax
1400084f7  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xa0]
140008500  vpmovmskb eax, ymm1
140008504  xor edi, edi
140008506  popcnt edi, eax
14000850a  add rdi, r11
14000850d  add rdi, rsi
140008510  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xc0]
140008519  vpmovmskb eax, ymm1
14000851d  xor r11d, r11d
140008520  popcnt r11d, eax
140008525  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + rdx + 0xe0]
14000852e  vpmovmskb eax, ymm1
140008532  popcnt eax, eax
140008536  add rax, r11
140008539  add rax, rdi
14000853c  add rdx, 0x100
140008543  add r10d, -0x8
140008547  jne 0x1400084a0 <.text+0x74a0>
14000854d  test r9b, 0x7
140008551  je 0x14000858b <.text+0x758b>
140008553  add rcx, rdx
140008556  inc r8b
140008559  movzx edx, r8b
14000855d  and edx, 0x7
140008560  shl edx, 0x5
140008563  xor r8d, r8d
140008566  vpbroadcastd ymm0, dword ptr [rip + 0x1be9d] # 0x14002440c
14000856f  nop
140008570  vpcmpeqb ymm1, ymm0, ymmword ptr [rcx + r8]
140008576  vpmovmskb r9d, ymm1
14000857a  popcnt r9d, r9d
14000857f  add rax, r9
140008582  add r8, 0x20
140008586  cmp edx, r8d
140008589  jne 0x140008570 <.text+0x7570>
14000858b  pop rdi
14000858c  pop rsi
14000858d  vzeroupper
140008590  ret
140008591  nop word ptr cs:[rax + rax]
