140004670  push rsi
140004671  push rdi
140004672  push rbx
140004673  sub rsp, 0xa0
14000467a  vmovdqa xmmword ptr [rsp + 0x90], xmm15
140004683  vmovdqa xmmword ptr [rsp + 0x80], xmm14
14000468c  vmovdqa xmmword ptr [rsp + 0x70], xmm13
140004692  vmovdqa xmmword ptr [rsp + 0x60], xmm12
140004698  vmovdqa xmmword ptr [rsp + 0x50], xmm11
14000469e  vmovdqa xmmword ptr [rsp + 0x40], xmm10
1400046a4  vmovdqa xmmword ptr [rsp + 0x30], xmm9
1400046aa  vmovdqa xmmword ptr [rsp + 0x20], xmm8
1400046b0  vmovdqa xmmword ptr [rsp + 0x10], xmm7
1400046b6  vmovdqa xmmword ptr [rsp], xmm6
1400046bb  movsxd rax, edx
1400046be  xor r10d, r10d
1400046c1  cmp r9d, 0x2
1400046c5  sete r10b
1400046c9  lea rdx, [r10 + rax]
1400046cd  cmp r9d, 0x2
1400046d1  jne 0x1400046fa <.text+0x36fa>
1400046d3  cmp rdx, 0x2
1400046d7  jb 0x140004712 <.text+0x3712>
1400046d9  lea r8, [rax + r10]
1400046dd  dec r8
1400046e0  add rax, r10
1400046e3  add rax, -0x2
1400046e7  mov edx, r8d
1400046ea  and edx, 0x3
1400046ed  cmp rax, 0x3
1400046f1  jae 0x140004730 <.text+0x3730>
1400046f3  xor eax, eax
1400046f5  jmp 0x140004804 <.text+0x3804>
1400046fa  test rdx, rdx
1400046fd  je 0x140004712 <.text+0x3712>
1400046ff  cmp rdx, 0x4
140004703  jae 0x140004719 <.text+0x3719>
140004705  xor r11d, r11d
140004708  xor eax, eax
14000470a  mov r8, rcx
14000470d  jmp 0x140004a9f <.text+0x3a9f>
140004712  xor eax, eax
140004714  jmp 0x140004ae9 <.text+0x3ae9>
140004719  cmp rdx, 0x10
14000471d  jae 0x14000484e <.text+0x384e>
140004723  xor r10d, r10d
140004726  xor r11d, r11d
140004729  xor eax, eax
14000472b  jmp 0x1400049e4 <.text+0x39e4>
140004730  and r8, -0x4
140004734  xor eax, eax
140004736  mov r10, rcx
140004739  jmp 0x14000476c <.text+0x376c>
14000473b  nop dword ptr [rax + rax]
140004740  movzx ebx, byte ptr [rcx]
140004743  and bl, -0x2
140004746  xor r10d, r10d
140004749  cmp bl, 0x38
14000474c  sete r10b
140004750  add r9, rax
140004753  add r11, r9
140004756  add rsi, r11
140004759  mov rax, rsi
14000475c  add rax, r10
14000475f  mov r10, rcx
140004762  add r8, -0x4
140004766  je 0x1400047fb <.text+0x37fb>
14000476c  cmp byte ptr [r10], 0x3d
140004770  jne 0x1400047b0 <.text+0x37b0>
140004772  movzx ecx, byte ptr [r10 + 0x1]
140004777  and cl, -0x2
14000477a  xor r9d, r9d
14000477d  cmp cl, 0x38
140004780  sete r9b
140004784  cmp byte ptr [r10 + 0x1], 0x3d
140004789  je 0x1400047ba <.text+0x37ba>
14000478b  xor r11d, r11d
14000478e  cmp byte ptr [r10 + 0x2], 0x3d
140004793  je 0x1400047d3 <.text+0x37d3>
140004795  xor esi, esi
140004797  lea rcx, [r10 + 0x4]
14000479b  cmp byte ptr [r10 + 0x3], 0x3d
1400047a0  je 0x140004740 <.text+0x3740>
1400047a2  jmp 0x1400047f3 <.text+0x37f3>
1400047a4  nop word ptr cs:[rax + rax]
1400047b0  xor r9d, r9d
1400047b3  cmp byte ptr [r10 + 0x1], 0x3d
1400047b8  jne 0x14000478b <.text+0x378b>
1400047ba  movzx ecx, byte ptr [r10 + 0x2]
1400047bf  and cl, -0x2
1400047c2  xor r11d, r11d
1400047c5  cmp cl, 0x38
1400047c8  sete r11b
1400047cc  cmp byte ptr [r10 + 0x2], 0x3d
1400047d1  jne 0x140004795 <.text+0x3795>
1400047d3  movzx ecx, byte ptr [r10 + 0x3]
1400047d8  and cl, -0x2
1400047db  xor esi, esi
1400047dd  cmp cl, 0x38
1400047e0  sete sil
1400047e4  lea rcx, [r10 + 0x4]
1400047e8  cmp byte ptr [r10 + 0x3], 0x3d
1400047ed  je 0x140004740 <.text+0x3740>
1400047f3  xor r10d, r10d
1400047f6  jmp 0x140004750 <.text+0x3750>
1400047fb  test rdx, rdx
1400047fe  je 0x140004ae9 <.text+0x3ae9>
140004804  xor r8d, r8d
140004807  jmp 0x140004834 <.text+0x3834>
140004809  nop dword ptr [rax]
140004810  movzx r10d, byte ptr [rcx + r8 + 0x1]
140004816  and r10b, -0x2
14000481a  xor r9d, r9d
14000481d  cmp r10b, 0x38
140004821  sete r9b
140004825  add rax, r9
140004828  inc r8
14000482b  cmp rdx, r8
14000482e  je 0x140004ae9 <.text+0x3ae9>
140004834  cmp byte ptr [rcx + r8], 0x3d
140004839  je 0x140004810 <.text+0x3810>
14000483b  xor r9d, r9d
14000483e  add rax, r9
140004841  inc r8
140004844  cmp rdx, r8
140004847  jne 0x140004834 <.text+0x3834>
140004849  jmp 0x140004ae9 <.text+0x3ae9>
14000484e  cmp r9d, 0x1
140004852  sete al
140004855  mov r10, rdx
140004858  and r10, -0x10
14000485c  lea r8, [rcx + r10]
140004860  vmovd xmm0, eax
140004864  vpbroadcastb xmm1, xmm0
140004869  vpxor xmm0, xmm0, xmm0
14000486d  xor eax, eax
14000486f  vpbroadcastq ymm7, qword ptr [rip + 0x1fb88] # 0x140024400
140004878  vpxor xmm9, xmm9, xmm9
14000487d  vpxor xmm10, xmm10, xmm10
140004882  vpxor xmm11, xmm11, xmm11
140004887  vpxor xmm2, xmm2, xmm2
14000488b  vpxor xmm3, xmm3, xmm3
14000488f  vpxor xmm4, xmm4, xmm4
140004893  vpxor xmm5, xmm5, xmm5
140004897  nop word ptr [rax + rax]
1400048a0  vmovd xmm15, dword ptr [rcx + rax]
1400048a5  vmovd xmm14, dword ptr [rcx + rax + 0x4]
1400048ab  vmovd xmm13, dword ptr [rcx + rax + 0x8]
1400048b1  vmovd xmm12, dword ptr [rcx + rax + 0xc]
1400048b7  vpbroadcastd xmm8, dword ptr [rip + 0x1fb4c] # 0x14002440c
1400048c0  vpcmpeqb xmm6, xmm15, xmm8
1400048c5  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
1400048ca  vpand ymm6, ymm6, ymm7
1400048ce  vpaddq ymm0, ymm0, ymm6
1400048d2  vpcmpeqb xmm6, xmm14, xmm8
1400048d7  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
1400048dc  vpand ymm6, ymm6, ymm7
1400048e0  vpaddq ymm9, ymm9, ymm6
1400048e4  vpcmpeqb xmm6, xmm13, xmm8
1400048e9  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
1400048ee  vpand ymm6, ymm6, ymm7
1400048f2  vpaddq ymm10, ymm10, ymm6
1400048f6  vpcmpeqb xmm6, xmm12, xmm8
1400048fb  vpmovzxbq ymm6, xmm6 # ymm6 = xmm6[0],zero,zero,zero,zero,zero,zero,zero,xmm6[1],zero,zero,zero,zero,zero,zero,zero,xmm6[2],zero,zero,zero,zero,zero,zero,zero,xmm6[3],zero,zero,zero,zero,zero,zero,zero
140004900  vpand ymm6, ymm6, ymm7
140004904  vpaddq ymm11, ymm11, ymm6
140004908  vpbroadcastd xmm8, dword ptr [rip + 0x1faf7] # 0x140024408
140004911  vpcmpeqb xmm6, xmm15, xmm8
140004916  vpmovsxbd xmm6, xmm6
14000491b  vpand xmm6, xmm1, xmm6
14000491f  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004924  vpand ymm6, ymm6, ymm7
140004928  vpaddq ymm2, ymm2, ymm6
14000492c  vpcmpeqb xmm6, xmm14, xmm8
140004931  vpmovsxbd xmm6, xmm6
140004936  vpand xmm6, xmm1, xmm6
14000493a  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
14000493f  vpand ymm6, ymm6, ymm7
140004943  vpaddq ymm3, ymm3, ymm6
140004947  vpcmpeqb xmm6, xmm13, xmm8
14000494c  vpmovsxbd xmm6, xmm6
140004951  vpand xmm6, xmm1, xmm6
140004955  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
14000495a  vpand ymm6, ymm6, ymm7
14000495e  vpaddq ymm4, ymm4, ymm6
140004962  vpcmpeqb xmm6, xmm12, xmm8
140004967  vpmovsxbd xmm6, xmm6
14000496c  vpand xmm6, xmm1, xmm6
140004970  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004975  vpand ymm6, ymm6, ymm7
140004979  vpaddq ymm5, ymm5, ymm6
14000497d  add rax, 0x10
140004981  cmp r10, rax
140004984  jne 0x1400048a0 <.text+0x38a0>
14000498a  vpaddq ymm0, ymm9, ymm0
14000498e  vpaddq ymm0, ymm10, ymm0
140004992  vpaddq ymm0, ymm11, ymm0
140004996  vextracti128 xmm1, ymm0, 0x1
14000499c  vpaddq xmm0, xmm0, xmm1
1400049a0  vpshufd xmm1, xmm0, 0xee # xmm1 = xmm0[2,3,2,3]
1400049a5  vpaddq xmm0, xmm0, xmm1
1400049a9  vmovq r11, xmm0
1400049ae  vpaddq ymm0, ymm3, ymm2
1400049b2  vpaddq ymm0, ymm4, ymm0
1400049b6  vpaddq ymm0, ymm5, ymm0
1400049ba  vextracti128 xmm1, ymm0, 0x1
1400049c0  vpaddq xmm0, xmm0, xmm1
1400049c4  vpshufd xmm1, xmm0, 0xee # xmm1 = xmm0[2,3,2,3]
1400049c9  vpaddq xmm0, xmm0, xmm1
1400049cd  vmovq rax, xmm0
1400049d2  cmp rdx, r10
1400049d5  je 0x140004ae2 <.text+0x3ae2>
1400049db  test dl, 0xc
1400049de  je 0x140004a9f <.text+0x3a9f>
1400049e4  cmp r9d, 0x1
1400049e8  sete dil
1400049ec  mov rsi, rdx
1400049ef  and rsi, -0x4
1400049f3  lea r8, [rcx + rsi]
1400049f7  vmovq xmm1, r11
1400049fc  vmovq xmm0, rax
140004a01  vmovd xmm2, edi
140004a05  vpbroadcastb xmm2, xmm2
140004a0a  vpbroadcastd xmm3, dword ptr [rip + 0x1f9f9] # 0x14002440c
140004a13  vpbroadcastq ymm4, qword ptr [rip + 0x1f9e4] # 0x140024400
140004a1c  vpbroadcastd xmm5, dword ptr [rip + 0x1f9e3] # 0x140024408
140004a25  nop word ptr cs:[rax + rax]
140004a30  vmovd xmm6, dword ptr [rcx + r10]
140004a36  vpcmpeqb xmm7, xmm6, xmm3
140004a3a  vpmovzxbq ymm7, xmm7 # ymm7 = xmm7[0],zero,zero,zero,zero,zero,zero,zero,xmm7[1],zero,zero,zero,zero,zero,zero,zero,xmm7[2],zero,zero,zero,zero,zero,zero,zero,xmm7[3],zero,zero,zero,zero,zero,zero,zero
140004a3f  vpand ymm7, ymm7, ymm4
140004a43  vpaddq ymm1, ymm1, ymm7
140004a47  vpcmpeqb xmm6, xmm6, xmm5
140004a4b  vpmovsxbd xmm6, xmm6
140004a50  vpand xmm6, xmm2, xmm6
140004a54  vpmovzxdq ymm6, xmm6 # ymm6 = xmm6[0],zero,xmm6[1],zero,xmm6[2],zero,xmm6[3],zero
140004a59  vpand ymm6, ymm6, ymm4
140004a5d  vpaddq ymm0, ymm0, ymm6
140004a61  add r10, 0x4
140004a65  cmp rsi, r10
140004a68  jne 0x140004a30 <.text+0x3a30>
140004a6a  vextracti128 xmm2, ymm1, 0x1
140004a70  vpaddq xmm1, xmm1, xmm2
140004a74  vpshufd xmm2, xmm1, 0xee # xmm2 = xmm1[2,3,2,3]
140004a79  vpaddq xmm1, xmm1, xmm2
140004a7d  vmovq r11, xmm1
140004a82  vextracti128 xmm1, ymm0, 0x1
140004a88  vpaddq xmm0, xmm0, xmm1
140004a8c  vpshufd xmm1, xmm0, 0xee # xmm1 = xmm0[2,3,2,3]
140004a91  vpaddq xmm0, xmm0, xmm1
140004a95  vmovq rax, xmm0
140004a9a  cmp rdx, rsi
140004a9d  je 0x140004ae2 <.text+0x3ae2>
140004a9f  add rcx, rdx
140004aa2  nop word ptr cs:[rax + rax]
140004ab0  cmp r9d, 0x1
140004ab4  sete dl
140004ab7  movzx r10d, byte ptr [r8]
140004abb  inc r8
140004abe  xor esi, esi
140004ac0  cmp r10b, 0x52
140004ac4  sete sil
140004ac8  add r11, rsi
140004acb  cmp r10b, 0xa
140004acf  sete r10b
140004ad3  and r10b, dl
140004ad6  movzx edx, r10b
140004ada  add rax, rdx
140004add  cmp r8, rcx
140004ae0  jne 0x140004ab0 <.text+0x3ab0>
140004ae2  shl rax, 0x20
140004ae6  or rax, r11
140004ae9  vmovaps xmm6, xmmword ptr [rsp]
140004aee  vmovaps xmm7, xmmword ptr [rsp + 0x10]
140004af4  vmovaps xmm8, xmmword ptr [rsp + 0x20]
140004afa  vmovaps xmm9, xmmword ptr [rsp + 0x30]
140004b00  vmovaps xmm10, xmmword ptr [rsp + 0x40]
140004b06  vmovaps xmm11, xmmword ptr [rsp + 0x50]
140004b0c  vmovaps xmm12, xmmword ptr [rsp + 0x60]
140004b12  vmovaps xmm13, xmmword ptr [rsp + 0x70]
140004b18  vmovaps xmm14, xmmword ptr [rsp + 0x80]
140004b21  vmovaps xmm15, xmmword ptr [rsp + 0x90]
140004b2a  add rsp, 0xa0
140004b31  pop rbx
140004b32  pop rdi
140004b33  pop rsi
140004b34  vzeroupper
140004b37  ret
