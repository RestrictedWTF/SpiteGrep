1400045a0  cmp edx, 0x20
1400045a3  jb 0x14000476a <.text+0x376a>
1400045a9  movsxd rdx, edx
1400045ac  add rdx, -0x20
1400045b0  mov r9, rdx
1400045b3  shr r9, 0x5
1400045b7  inc r9
1400045ba  mov eax, r9d
1400045bd  and eax, 0x7
1400045c0  cmp rdx, 0xe0
1400045c7  jae 0x1400045d0 <.text+0x35d0>
1400045c9  xor edx, edx
1400045cb  jmp 0x14000471b <.text+0x371b>
1400045d0  and r9, -0x8
1400045d4  xor edx, edx
1400045d6  vpbroadcastd ymm0, dword ptr [rip + 0x1fe2d] # 0x14002440c
1400045df  vpbroadcastd ymm1, dword ptr [rip + 0x1fe20] # 0x140024408
1400045e8  nop dword ptr [rax + rax]
1400045f0  vmovdqu ymm2, ymmword ptr [rcx]
1400045f4  vpcmpeqb ymm3, ymm2, ymm0
1400045f8  vpmovmskb r10d, ymm3
1400045fc  vpcmpeqb ymm2, ymm2, ymm1
140004600  vpmovmskb r11d, ymm2
140004604  shl r11, 0x20
140004608  or r11, r10
14000460b  mov qword ptr [r8 + 8*rdx], r11
14000460f  vmovdqu ymm2, ymmword ptr [rcx + 0x20]
140004614  vpcmpeqb ymm3, ymm2, ymm0
140004618  vpmovmskb r10d, ymm3
14000461c  vpcmpeqb ymm2, ymm2, ymm1
140004620  vpmovmskb r11d, ymm2
140004624  shl r11, 0x20
140004628  or r11, r10
14000462b  mov qword ptr [r8 + 8*rdx + 0x8], r11
140004630  vmovdqu ymm2, ymmword ptr [rcx + 0x40]
140004635  vpcmpeqb ymm3, ymm2, ymm0
140004639  vpmovmskb r10d, ymm3
14000463d  vpcmpeqb ymm2, ymm2, ymm1
140004641  vpmovmskb r11d, ymm2
140004645  shl r11, 0x20
140004649  or r11, r10
14000464c  mov qword ptr [r8 + 8*rdx + 0x10], r11
140004651  vmovdqu ymm2, ymmword ptr [rcx + 0x60]
140004656  vpcmpeqb ymm3, ymm2, ymm0
14000465a  vpmovmskb r10d, ymm3
14000465e  vpcmpeqb ymm2, ymm2, ymm1
140004662  vpmovmskb r11d, ymm2
140004666  shl r11, 0x20
14000466a  or r11, r10
14000466d  mov qword ptr [r8 + 8*rdx + 0x18], r11
140004672  vmovdqu ymm2, ymmword ptr [rcx + 0x80]
14000467a  vpcmpeqb ymm3, ymm2, ymm0
14000467e  vpmovmskb r10d, ymm3
140004682  vpcmpeqb ymm2, ymm2, ymm1
140004686  vpmovmskb r11d, ymm2
14000468a  shl r11, 0x20
14000468e  or r11, r10
140004691  mov qword ptr [r8 + 8*rdx + 0x20], r11
140004696  vmovdqu ymm2, ymmword ptr [rcx + 0xa0]
14000469e  vpcmpeqb ymm3, ymm2, ymm0
1400046a2  vpmovmskb r10d, ymm3
1400046a6  vpcmpeqb ymm2, ymm2, ymm1
1400046aa  vpmovmskb r11d, ymm2
1400046ae  shl r11, 0x20
1400046b2  or r11, r10
1400046b5  mov qword ptr [r8 + 8*rdx + 0x28], r11
1400046ba  vmovdqu ymm2, ymmword ptr [rcx + 0xc0]
1400046c2  vpcmpeqb ymm3, ymm2, ymm0
1400046c6  vpmovmskb r10d, ymm3
1400046ca  vpcmpeqb ymm2, ymm2, ymm1
1400046ce  vpmovmskb r11d, ymm2
1400046d2  shl r11, 0x20
1400046d6  or r11, r10
1400046d9  mov qword ptr [r8 + 8*rdx + 0x30], r11
1400046de  vmovdqu ymm2, ymmword ptr [rcx + 0xe0]
1400046e6  add rcx, 0x100
1400046ed  vpcmpeqb ymm3, ymm2, ymm0
1400046f1  vpmovmskb r10d, ymm3
1400046f5  vpcmpeqb ymm2, ymm2, ymm1
1400046f9  vpmovmskb r11d, ymm2
1400046fd  shl r11, 0x20
140004701  or r11, r10
140004704  mov qword ptr [r8 + 8*rdx + 0x38], r11
140004709  add rdx, 0x8
14000470d  cmp r9, rdx
140004710  jne 0x1400045f0 <.text+0x35f0>
140004716  test rax, rax
140004719  je 0x14000476a <.text+0x376a>
14000471b  lea rdx, [r8 + 8*rdx]
14000471f  shl eax, 0x3
140004722  xor r8d, r8d
140004725  vpbroadcastd ymm0, dword ptr [rip + 0x1fcde] # 0x14002440c
14000472e  vpbroadcastd ymm1, dword ptr [rip + 0x1fcd1] # 0x140024408
140004737  nop word ptr [rax + rax]
140004740  vmovdqu ymm2, ymmword ptr [rcx + 4*r8]
140004746  vpcmpeqb ymm3, ymm2, ymm0
14000474a  vpmovmskb r9d, ymm3
14000474e  vpcmpeqb ymm2, ymm2, ymm1
140004752  vpmovmskb r10d, ymm2
140004756  shl r10, 0x20
14000475a  or r10, r9
14000475d  mov qword ptr [rdx + r8], r10
140004761  add r8, 0x8
140004765  cmp rax, r8
140004768  jne 0x140004740 <.text+0x3740>
14000476a  xor eax, eax
14000476c  vzeroupper
14000476f  ret
