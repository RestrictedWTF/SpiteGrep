140004b90  push rsi
140004b91  push rdi
140004b92  push rbx
140004b93  sub rsp, 0xa0
140004b9a  vmovdqa xmmword ptr [rsp + 0x90], xmm15
140004ba3  vmovdqa xmmword ptr [rsp + 0x80], xmm14
140004bac  vmovdqa xmmword ptr [rsp + 0x70], xmm13
140004bb2  vmovdqa xmmword ptr [rsp + 0x60], xmm12
140004bb8  vmovdqa xmmword ptr [rsp + 0x50], xmm11
140004bbe  vmovdqa xmmword ptr [rsp + 0x40], xmm10
140004bc4  vmovdqa xmmword ptr [rsp + 0x30], xmm9
140004bca  vmovdqa xmmword ptr [rsp + 0x20], xmm8
140004bd0  vmovdqa xmmword ptr [rsp + 0x10], xmm7
140004bd6  vmovdqa xmmword ptr [rsp], xmm6
140004bdb  movsxd rax, edx
140004bde  xor r10d, r10d
140004be1  cmp r9d, 0x2
140004be5  sete r10b
140004be9  lea rdx, [r10 + rax]
140004bed  cmp r9d, 0x2
140004bf1  jne 0x140004c1a <.text+0x3c1a>
140004bf3  cmp rdx, 0x2
140004bf7  jb 0x140004c32 <.text+0x3c32>
140004bf9  lea r8, [rax + r10]
140004bfd  dec r8
140004c00  add rax, r10
140004c03  add rax, -0x2
140004c07  mov edx, r8d
140004c0a  and edx, 0x3
140004c0d  cmp rax, 0x3
140004c11  jae 0x140004c50 <.text+0x3c50>
140004c13  xor eax, eax
140004c15  jmp 0x140004d24 <.text+0x3d24>
140004c1a  test rdx, rdx
140004c1d  je 0x140004c32 <.text+0x3c32>
140004c1f  cmp rdx, 0x4
140004c23  jae 0x140004c39 <.text+0x3c39>
140004c25  xor r11d, r11d
140004c28  xor eax, eax
140004c2a  mov r8, rcx
140004c2d  jmp 0x140004fbf <.text+0x3fbf>
140004c32  xor eax, eax
140004c34  jmp 0x140005009 <.text+0x4009>
140004c39  cmp rdx, 0x10
140004c3d  jae 0x140004d6e <.text+0x3d6e>
140004c43  xor r10d, r10d
140004c46  xor r11d, r11d
140004c49  xor eax, eax
140004c4b  jmp 0x140004f04 <.text+0x3f04>
140004c50  and r8, -0x4
140004c54  xor eax, eax
140004c56  mov r10, rcx
140004c59  jmp 0x140004c8c <.text+0x3c8c>
140004c5b  nop dword ptr [rax + rax]
140004c60  movzx ebx, byte ptr [rcx]
140004c63  and bl, -0x2
140004c66  xor r10d, r10d
140004c69  cmp bl, 0x38
140004c6c  sete r10b
140004c70  add r9, rax
140004c73  add r11, r9
140004c76  add rsi, r11
140004c79  mov rax, rsi
140004c7c  add rax, r10
140004c7f  mov r10, rcx
140004c82  add r8, -0x4
140004c86  je 0x140004d1b <.text+0x3d1b>
140004c8c  cmp byte ptr [r10], 0x3d
140004c90  jne 0x140004cd0 <.text+0x3cd0>
140004c92  movzx ecx, byte ptr [r10 + 0x1]
140004c97  and cl, -0x2
140004c9a  xor r9d, r9d
140004c9d  cmp cl, 0x38
140004ca0  sete r9b
140004ca4  cmp byte ptr [r10 + 0x1], 0x3d
140004ca9  je 0x140004cda <.text+0x3cda>
140004cab  xor r11d, r11d
140004cae  cmp byte ptr [r10 + 0x2], 0x3d
140004cb3  je 0x140004cf3 <.text+0x3cf3>
140004cb5  xor esi, esi
140004cb7  lea rcx, [r10 + 0x4]
140004cbb  cmp byte ptr [r10 + 0x3], 0x3d
140004cc0  je 0x140004c60 <.text+0x3c60>
140004cc2  jmp 0x140004d13 <.text+0x3d13>
140004cc4  nop word ptr cs:[rax + rax]
140004cd0  xor r9d, r9d
140004cd3  cmp byte ptr [r10 + 0x1], 0x3d
140004cd8  jne 0x140004cab <.text+0x3cab>
140004cda  movzx ecx, byte ptr [r10 + 0x2]
140004cdf  and cl, -0x2
140004ce2  xor r11d, r11d
140004ce5  cmp cl, 0x38
140004ce8  sete r11b
140004cec  cmp byte ptr [r10 + 0x2], 0x3d
140004cf1  jne 0x140004cb5 <.text+0x3cb5>
140004cf3  movzx ecx, byte ptr [r10 + 0x3]
140004cf8  and cl, -0x2
140004cfb  xor esi, esi
140004cfd  cmp cl, 0x38
140004d00  sete sil
140004d04  lea rcx, [r10 + 0x4]
140004d08  cmp byte ptr [r10 + 0x3], 0x3d
140004d0d  je 0x140004c60 <.text+0x3c60>
140004d13  xor r10d, r10d
140004d16  jmp 0x140004c70 <.text+0x3c70>
140004d1b  test rdx, rdx
140004d1e  je 0x140005009 <.text+0x4009>
140004d24  xor r8d, r8d
140004d27  jmp 0x140004d54 <.text+0x3d54>
140004d29  nop dword ptr [rax]
140004d30  movzx r10d, byte ptr [rcx + r8 + 0x1]
140004d36  and r10b, -0x2
140004d3a  xor r9d, r9d
140004d3d  cmp r10b, 0x38
140004d41  sete r9b
140004d45  add rax, r9
140004d48  inc r8
140004d4b  cmp rdx, r8
140004d4e  je 0x140005009 <.text+0x4009>
140004d54  cmp byte ptr [rcx + r8], 0x3d
140004d59  je 0x140004d30 <.text+0x3d30>
140004d5b  xor r9d, r9d
140004d5e  add rax, r9
140004d61  inc r8
140004d64  cmp rdx, r8
140004d67  jne 0x140004d54 <.text+0x3d54>
140004d69  jmp 0x140005009 <.text+0x4009>
140004d6e  cmp r9d, 0x1
140004d72  sete al
140004d75  mov r10, rdx
140004d78  and r10, -0x10
140004d7c  lea r8, [rcx + r10]
140004d80  vmovd xmm0, eax
140004d84  vpbroadcastb xmm1, xmm0
140004d89  vpxor xmm0, xmm0, xmm0
140004d8d  xor eax, eax
140004d8f  vpbroadcastq ymm7, qword ptr [rip + 0x1f668] # 0x140024400
140004d98  vpxor xmm9, xmm9, xmm9
140004d9d  vpxor xmm10, xmm10, xmm10
140004da2  vpxor xmm11, xmm11, xmm11
140004da7  vpxor xmm2, xmm2, xmm2
140004dab  vpxor xmm3, xmm3, xmm3
140004daf  vpxor xmm4, xmm4, xmm4
140004db3  vpxor xmm5, xmm5, xmm5
140004db7  nop word ptr [rax + rax]
140004dc0  vmovd xmm15, dword ptr [rcx + rax]
140004dc5  vmovd xmm14, dword ptr [rcx + rax + 0x4]
140004dcb  vmovd xmm13, dword ptr [rcx + rax + 0x8]
140004dd1  vmovd xmm12, dword ptr [rcx + rax + 0xc]
140004dd7  vpbroadcastd xmm8, dword ptr [rip + 0x1f62c] # 0x14002440c
140004de0  vpcmpeqb xmm6, xmm15, xmm8
140004de5  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
140004dea  vpand ymm6, ymm6, ymm7
140004dee  vpaddq ymm0, ymm0, ymm6
140004df2  vpcmpeqb xmm6, xmm14, xmm8
140004df7  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
140004dfc  vpand ymm6, ymm6, ymm7
140004e00  vpaddq ymm9, ymm9, ymm6
140004e04  vpcmpeqb xmm6, xmm13, xmm8
140004e09  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
140004e0e  vpand ymm6, ymm6, ymm7
140004e12  vpaddq ymm10, ymm10, ymm6
140004e16  vpcmpeqb xmm6, xmm12, xmm8
140004e1b  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
140004e20  vpand ymm6, ymm6, ymm7
140004e24  vpaddq ymm11, ymm11, ymm6
140004e28  vpbroadcastd xmm8, dword ptr [rip + 0x1f5d7] # 0x140024408
140004e31  vpcmpeqb xmm6, xmm15, xmm8
140004e36  vpmovsxbd xmm6, xmm6
140004e3b  vpand xmm6, xmm1, xmm6
140004e3f  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004e44  vpand ymm6, ymm6, ymm7
140004e48  vpaddq ymm2, ymm2, ymm6
140004e4c  vpcmpeqb xmm6, xmm14, xmm8
140004e51  vpmovsxbd xmm6, xmm6
140004e56  vpand xmm6, xmm1, xmm6
140004e5a  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004e5f  vpand ymm6, ymm6, ymm7
140004e63  vpaddq ymm3, ymm3, ymm6
140004e67  vpcmpeqb xmm6, xmm13, xmm8
140004e6c  vpmovsxbd xmm6, xmm6
140004e71  vpand xmm6, xmm1, xmm6
140004e75  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004e7a  vpand ymm6, ymm6, ymm7
140004e7e  vpaddq ymm4, ymm4, ymm6
140004e82  vpcmpeqb xmm6, xmm12, xmm8
140004e87  vpmovsxbd xmm6, xmm6
140004e8c  vpand xmm6, xmm1, xmm6
140004e90  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004e95  vpand ymm6, ymm6, ymm7
140004e99  vpaddq ymm5, ymm5, ymm6
140004e9d  add rax, 0x10
140004ea1  cmp r10, rax
140004ea4  jne 0x140004dc0 <.text+0x3dc0>
140004eaa  vpaddq ymm0, ymm9, ymm0
140004eae  vpaddq ymm0, ymm10, ymm0
140004eb2  vpaddq ymm0, ymm11, ymm0
140004eb6  vextracti128 xmm1, ymm0, 0x1
140004ebc  vpaddq xmm0, xmm0, xmm1
140004ec0  vpshufd xmm1, xmm0, 0xee # xmm1 = xmm0[2,3,2,3]
140004ec5  vpaddq xmm0, xmm0, xmm1
140004ec9  vmovq r11, xmm0
140004ece  vpaddq ymm0, ymm3, ymm2
140004ed2  vpaddq ymm0, ymm4, ymm0
140004ed6  vpaddq ymm0, ymm5, ymm0
140004eda  vextracti128 xmm1, ymm0, 0x1
140004ee0  vpaddq xmm0, xmm0, xmm1
140004ee4  vpshufd xmm1, xmm0, 0xee # xmm1 = xmm0[2,3,2,3]
140004ee9  vpaddq xmm0, xmm0, xmm1
140004eed  vmovq rax, xmm0
140004ef2  cmp rdx, r10
140004ef5  je 0x140005002 <.text+0x4002>
140004efb  test dl, 0xc
140004efe  je 0x140004fbf <.text+0x3fbf>
140004f04  cmp r9d, 0x1
140004f08  sete dil
140004f0c  mov rsi, rdx
140004f0f  and rsi, -0x4
140004f13  lea r8, [rcx + rsi]
140004f17  vmovq xmm1, r11
140004f1c  vmovq xmm0, rax
140004f21  vmovd xmm2, edi
140004f25  vpbroadcastb xmm2, xmm2
140004f2a  vpbroadcastd xmm3, dword ptr [rip + 0x1f4d9] # 0x14002440c
140004f33  vpbroadcastq ymm4, qword ptr [rip + 0x1f4c4] # 0x140024400
140004f3c  vpbroadcastd xmm5, dword ptr [rip + 0x1f4c3] # 0x140024408
140004f45  nop word ptr cs:[rax + rax]
140004f50  vmovd xmm6, dword ptr [rcx + r10]
140004f56  vpcmpeqb xmm7, xmm6, xmm3
140004f5a  vpmovzxbq ymm7, xmm7 # ymm7 = xmm7[0],zero,zero,zero,zero,zero,zero,zero,xmm7[1],zero,zero,zero,zero,zero,zero,zero,xmm7[2],zero,zero,zero,zero,zero,zero,zero,xmm7[3],zero,zero,zero,zero,zero,zero,zero
140004f5f  vpand ymm7, ymm7, ymm4
140004f63  vpaddq ymm1, ymm1, ymm7
140004f67  vpcmpeqb xmm6, xmm6, xmm5
140004f6b  vpmovsxbd xmm6, xmm6
140004f70  vpand xmm6, xmm2, xmm6
140004f74  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004f79  vpand ymm6, ymm6, ymm4
140004f7d  vpaddq ymm0, ymm0, ymm6
140004f81  add r10, 0x4
140004f85  cmp rsi, r10
140004f88  jne 0x140004f50 <.text+0x3f50>
140004f8a  vextracti128 xmm2, ymm1, 0x1
140004f90  vpaddq xmm1, xmm1, xmm2
140004f94  vpshufd xmm2, xmm1, 0xee # xmm2 = xmm1[2,3,2,3]
140004f99  vpaddq xmm1, xmm1, xmm2
140004f9d  vmovq r11, xmm1
140004fa2  vextracti128 xmm1, ymm0, 0x1
140004fa8  vpaddq xmm0, xmm0, xmm1
140004fac  vpshufd xmm1, xmm0, 0xee # xmm1 = xmm0[2,3,2,3]
140004fb1  vpaddq xmm0, xmm0, xmm1
140004fb5  vmovq rax, xmm0
140004fba  cmp rdx, rsi
140004fbd  je 0x140005002 <.text+0x4002>
140004fbf  add rcx, rdx
140004fc2  nop word ptr cs:[rax + rax]
140004fd0  cmp r9d, 0x1
140004fd4  sete dl
140004fd7  movzx r10d, byte ptr [r8]
140004fdb  inc r8
140004fde  xor esi, esi
140004fe0  cmp r10b, 0x52
140004fe4  sete sil
140004fe8  add r11, rsi
140004feb  cmp r10b, 0xa
140004fef  sete r10b
140004ff3  and r10b, dl
140004ff6  movzx edx, r10b
140004ffa  add rax, rdx
140004ffd  cmp r8, rcx
140005000  jne 0x140004fd0 <.text+0x3fd0>
140005002  shl rax, 0x20
140005006  or rax, r11
140005009  vmovaps xmm6, xmmword ptr [rsp]
14000500e  vmovaps xmm7, xmmword ptr [rsp + 0x10]
140005014  vmovaps xmm8, xmmword ptr [rsp + 0x20]
14000501a  vmovaps xmm9, xmmword ptr [rsp + 0x30]
140005020  vmovaps xmm10, xmmword ptr [rsp + 0x40]
140005026  vmovaps xmm11, xmmword ptr [rsp + 0x50]
14000502c  vmovaps xmm12, xmmword ptr [rsp + 0x60]
140005032  vmovaps xmm13, xmmword ptr [rsp + 0x70]
140005038  vmovaps xmm14, xmmword ptr [rsp + 0x80]
140005041  vmovaps xmm15, xmmword ptr [rsp + 0x90]
14000504a  add rsp, 0xa0
140005051  pop rbx
140005052  pop rdi
140005053  pop rsi
140005054  vzeroupper
140005057  ret
