1400057d0  push r14
1400057d2  push rsi
1400057d3  push rdi
1400057d4  push rbx
1400057d5  sub rsp, 0x28
1400057d9  mov ebx, r9d
1400057dc  mov rdi, rcx
1400057df  movsxd rsi, edx
1400057e2  add rsi, rcx
1400057e5  mov r14, qword ptr [rip + 0x2981c] # 0x14002f008
1400057ec  mov rax, qword ptr [r14]
1400057ef  mov cl, 0x52
1400057f1  mov rdx, rdi
1400057f4  mov r8, rsi
1400057f7  call rax
1400057f9  cmp ebx, 0x1
1400057fc  jne 0x14000581c <.text+0x481c>
1400057fe  mov r9, qword ptr [r14]
140005801  mov cl, 0xa
140005803  mov rdx, rdi
140005806  mov r8, rsi
140005809  mov rsi, rax
14000580c  call r9
14000580f  mov rcx, rax
140005812  mov rax, rsi
140005815  shl rcx, 0x20
140005819  or rax, rcx
14000581c  add rsp, 0x28
140005820  pop rbx
140005821  pop rdi
140005822  pop rsi
140005823  pop r14
140005825  ret
