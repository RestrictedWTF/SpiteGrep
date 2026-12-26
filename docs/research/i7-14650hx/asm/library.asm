140005130  push r14
140005132  push rsi
140005133  push rdi
140005134  push rbx
140005135  sub rsp, 0x28
140005139  mov ebx, r9d
14000513c  mov rdi, rcx
14000513f  movsxd rsi, edx
140005142  add rsi, rcx
140005145  mov r14, qword ptr [rip + 0x29ebc] # 0x14002f008
14000514c  mov rax, qword ptr [r14]
14000514f  mov cl, 0x52
140005151  mov rdx, rdi
140005154  mov r8, rsi
140005157  call rax
140005159  cmp ebx, 0x1
14000515c  jne 0x14000517c <.text+0x417c>
14000515e  mov r9, qword ptr [r14]
140005161  mov cl, 0xa
140005163  mov rdx, rdi
140005166  mov r8, rsi
140005169  mov rsi, rax
14000516c  call r9
14000516f  mov rcx, rax
140005172  mov rax, rsi
140005175  shl rcx, 0x20
140005179  or rax, rcx
14000517c  add rsp, 0x28
140005180  pop rbx
140005181  pop rdi
140005182  pop rsi
140005183  pop r14
140005185  ret
