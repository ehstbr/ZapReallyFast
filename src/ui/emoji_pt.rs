//! Portuguese emoji labels and search terms from Unicode CLDR.
/*
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2015-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0
*/
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) fn enabled(locale: crate::i18n::Locale) -> bool {
    matches!(locale, crate::i18n::Locale::PortugueseBrazil | crate::i18n::Locale::PortuguesePortugal)
}

pub(crate) fn fold(value: &str) -> String {
    value.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        '_' | '-' => ' ',
        c => c,
    }).collect()
}

struct Entry {
    label: &'static str,
    name: String,
    keywords: String,
}

static ENTRIES: LazyLock<HashMap<&'static str, Entry>> = LazyLock::new(|| {
    DATA.lines().filter_map(|line| {
        let mut fields = line.split('\t');
        let (glyph, label, terms) = (fields.next()?, fields.next()?, fields.next().unwrap_or_default());
        Some((glyph, Entry { label, name: fold(label), keywords: fold(terms) }))
    }).collect()
});

fn entry(glyph: &str) -> Option<&'static Entry> {
    ENTRIES.get(glyph).or_else(|| glyph.contains('\u{fe0f}').then(|| ENTRIES.get(glyph.replace('\u{fe0f}', "").as_str())).flatten())
}

pub(crate) fn label(glyph: &str) -> Option<&'static str> {
    entry(glyph).map(|item| item.label)
}

pub(crate) fn score(glyph: &str, query: &str) -> Option<u8> {
    let item = entry(glyph)?;
    if item.name == query { Some(0) }
    else if item.name.starts_with(query) { Some(1) }
    else if item.keywords.split_whitespace().any(|word| word == query) { Some(2) }
    else if item.name.contains(query) || item.keywords.contains(query) { Some(4) }
    else { None }
}

const DATA: &str = r###"
!	ponto de exclamação	atenção exclamação ponto
#	cerquilha	cerquilha hashtag número
#⃣	tecla: #	tecla
$	dólar	dinheiro dólar peso USD
%	porcentagem	percentagem por cento porcentagem
&	ampersand	ampersand e e comercial sinal tironiano
'	apóstrofo da máquina de escrever	apóstrofo aspas escrever máquina simples
)	parêntese de fechamento	colchete fechamento parêntese redondo
*	asterisco	asterisco curinga estrela
*⃣	tecla: *	tecla
+	sinal de mais	adição mais sinal
,	vírgula	vírgula
-	hífen	hífen menos traço
.	ponto final	final ponto
/	barra	barra oblíqua sólida
0⃣	tecla: 0	0 tecla zero
1⃣	tecla: 1	1 tecla um
2⃣	tecla: 2	2 dois tecla
3⃣	tecla: 3	3 tecla três
4⃣	tecla: 4	4 quatro tecla
5⃣	tecla: 5	5 cinco tecla
6⃣	tecla: 6	6 seis tecla
7⃣	tecla: 7	7 sete tecla
8⃣	tecla: 8	8 oito tecla
9⃣	tecla: 9	9 nove tecla
:	dois pontos	dois pontos
;	ponto e vírgula	ponto e vírgula
<	menor que	abrir menor que menos que tag
=	igual	iguais igual
>	maior que	fechar maior que mais que tag
?	ponto de interrogação	interrogação pergunta ponto
@	arroba	arobase arroba e-mail sinal
[	colchete quadrado de abertura	abertura colchete quadrado
\	barra inversa	barra inversa invertida
]	colchete quadrado de fechamento	colchete fechamento quadrado
^	acento circunflexo	acento chapéu circunflexo cunha divisão potência seta sinal xor
_	traço baixo	sublinhado traço baixo
`	acento grave	acento acentuação grave tom
{	chave de abertura	abertura chave esquerda
|	linha vertical	barra intersecção linha vertical
}	chave de fechamento	chave direita fechamento
~	til	til
¡	ponto de exclamação invertido	atenção exclamação invertido ponto
¢	centavo	centavo
£	libra	esterlina GBP libra moeda
¤	Moeda desconhecida
¥	iene	China chinês CNY iene JPY moeda yuan
§	seção	parágrafo parte seção símbolo
¨	trema	diérese trema umlaut
©	símbolo de copyright	copyright Copyright direitos autorais símbolo de copyright
«	aspas em linha para a esquerda	ângulo aspas chevron duplas esquerda francesas
¬	negação	não negação negado
®	símbolo de registrado	marca registrada Marca registrada marca registrada “R” Marca registrada “R” símbolo de registrado
°	grau	grau hora prova
±	mais ou menos	mais menos
²	número dois sobrescrito	dois número quadrado sobrescrito
³	número três sobrescrito	cubo número sobrescrito três
´	acento agudo	acento agudo tom
µ	sinal micro	medida micro sinal
¶	pé de mosca	caldeirão parágrafo pé de mosca
·	ponto mediano	mediano médio ponto
¹	número um sobrescrito	número sobrescrito um
»	aspas em linha para a direita	ângulo aspas chevron direção direita francesas
¿	ponto de interrogação invertido	interrogação invertido ponto
×	símbolo de multiplicação	multiplicação multiplicar símbolo vezes
÷	sinal de divisão	dividir divisão símbolo sinal
֏	Dram armênio
؋	Afegane afegão
،	vírgula árabe	árabe vírgula
؛	ponto e vírgula árabe	árabe ponto e vírgula
؟	ponto de interrogação árabe	árabe interrogação ponto
৳	Taka bengali
฿	Baht tailandês
៛	Riel cambojano
‐	traço de união	hífen traço união
–	meia-risca	meia-risca traço
—	travessão	traço travessão
―	barra horizontal	barra horizontal linha traço
‘	apóstrofo esquerdo	apóstrofo aspas esquerdo simples
’	apóstrofo direito	apóstrofo aspa direito simples única
‚	apóstrofo inferior direito	apóstrofo aspas direito inferior inferiores
“	aspas esquerdas	aspas citação duplas esquerdas inteligente
”	aspas direitas	aspas citação direitas duplas inteligente
„	aspas inferiores direitas	aspas citação direitas duplas inferiores inteligente
†	obelisco	adaga cruz obelisco óbelo
‡	obelisco duplo	adaga duplo obelisco óbelo
•	ponto lista	lista ponto
…	reticências	omissão pontos reticências três pontos
‧	ponto de hifenização	hífen hifenização ponto traço
‰	por mil	a cada mil mil permilagem por mil
′	plica	plica
″	plica dupla	plica plica dupla
‴	plica tripla	plica plica tripla
‸	circunflexo	circunflexo
※	marca de referência	marca referência
‼	dupla exclamação	! !! dupla exclamação exclamação exclamação dupla explosão ponto de exclamação duplo pontuação
‽	interrobangue	interrobangue
‾	linha superior	linha superior
⁂	asterismo	asterismo
⁄	barra de fração	barra fração
⁉	exclamação com interrogação	! !? ? exclamação exclamação com interrogação interrogação pergunta pontuação sinal
⁻	menos sobrescrito	menos sobrescrito
₡	Colón costarriquenho
₢	cruzeiros	BRB cruzeiros moeda
₣	franco francês	francês franco moeda
₤	lira	lira moeda
₥	mill	mill
₦	Naira nigeriana
₧	Peseta espanhola
₨	rupia	moeda rupia
₩	won	KPW KRW won
₪	Novo shekel israelense
₫	Dong vietnamita
€	euro	EUR euro moeda
₭	Kip laosiano
₮	Tugrik mongol
₰	centavo alemão	alemão centavo moeda pfennig
₱	peso	peso
₲	Guarani paraguaio
₳	austral	ARA austral moeda
₴	Hryvnia ucraniano
₵	Cedi ganês
₶	livre tournois	livre moeda tournois
₷	spesmilo	moeda spesmilo
₸	Tenge cazaque
₹	rupia indiana	Índia indiana moeda rupia
₺	Lira turca
₼	Manat azeri
₽	rublo	moeda rublo Rússia
₾	Lari georgiano
₿	bitcoin	bitcoin BTC
℗	símbolo de direitos autorais de fonograma	autorais direitos fonograma símbolo som
™	símbolo de marca registrada	marca registrada marca registrada “TM” Marca registrada “TM” símbolo símbolo de marca registrada
ℹ	informações	i informação informações símbolo símbolo de informações
←	seta apontando para a esquerda	direção esquerda seta
↑	seta apontando para cima	cima direção seta
→	seta apontando para a direita	direção direita seta
↓	seta apontando para baixo	baixo direção seta
↔	seta para esquerda e direita	flecha horizontal lados seta seta para esquerda e direita
↕	seta para cima e para baixo	flecha para baixo para cima seta seta para cima e para baixo vertical
↖	seta para cima e para a esquerda	diagonal superior esquerda direção flecha intercardinal noroeste seta seta para cima e para a esquerda seta para esquerda superior
↗	seta para cima e para a direita	diagonal direção direita flecha intercardinal nordeste seta superior
↘	seta para baixo e para a direita	diagonal direção direita flecha inferior intercardinal seta sudeste
↙	seta para baixo e para a esquerda	diagonal direção esquerda flecha inferior intercardinal seta sudoeste
↚	traçado de seta para a esquerda	esquerda seta traçado
↛	traçado de seta para a direita	direita seta traçado
↜	seta ondulada para a esquerda	esquerda ondulada seta
↝	seta ondulada para a direita	direita ondulada seta
↞	seta de duas pontas para a esquerda	duas dupla esquerda pontas seta
↟	seta de duas pontas para cima	cima duas dupla pontas seta
↠	seta de duas pontas para a direita	direita duas duplo pontas seta
↡	seta de duas pontas para baixo	baixo duas dupla pontas seta
↢	flecha com cauda para a esquerda	cauda esquerda flecha
↣	flecha com cauda para a direita	cauda direita flecha
↤	flecha com barra para a esquerda	barra esquerda flecha
↥	flecha com barra para cima	barra cima flecha
↦	flecha com barra para a direita	barra direita flecha
↧	flecha com barra para baixo	baixo barra flecha
↨	seta para cima e para baixo com base	baixo base cima seta
↩	seta curva da direita para a esquerda	curva flecha retorno seta seta curva da direita para a esquerda seta curva da direita para esquerda voltar à esquerda
↪	seta curva da esquerda para a direita	curva flecha retorno seta seta curva da esquerda para a direita seta curva da esquerda para direita voltar à direita
↫	seta para a esquerda com laço	esquerda laço seta
↬	seta para a direita com laço	direita laço seta
↭	seta ondulada bidirecional	bidirecional ondulada seta
↮	traçado de seta para direita e esquerda	direita esquerda seta traçado
↯	seta em zigue-zague para baixo	baixo seta zigue-zague
↰	seta para cima com ponta para esquerda	cima esquerda ponta seta virada virar
↱	seta para cima com ponta para direita	cima direita ponta seta virada virar
↲	seta para baixo com ponta para esquerda	baixo esquerda ponta seta virada virar
↳	seta para baixo com ponta para direita	baixo direita ponta seta virada virar
↴	seta para direita com ponta para baixo	baixo direita ponta seta virada virar
↵	seta para baixo com curva para esquerda	baixo canto curta curva esquerda pequena seta
↶	seta de semicírculo superior no sentido anti-horário	180° anti-horário baixo cima semicírculo seta superior
↷	seta de semicírculo superior no sentido horário	180° baixo cima horário semicírculo seta superior
↸	seta noroeste sob barra longa	barra longa noroeste seta
↹	seta para a esquerda da barra sobre seta para a direita da barra	barra direção direita esquerda sentido seta
↺	seta de círculo aberto no sentido anti-horário	360° aberto anti-horário atualizar círculo sentido seta
↻	seta de círculo aberto no sentido horário	360° aberto atualizar círculo direção horário sentido seta
↼	arpão para a esquerda com farpa para cima	arpão cima esquerda farpa
↽	arpão para a esquerda com farpa para baixo	arpão baixo esquerda farpa
↾	arpão para cima com farpa para a direita	arpão cima direita farpa
↿	arpão para cima com farpa para a esquerda	arpão cima esquerda farpa
⇀	arpão para a direita com farpa para cima	arpão cima direita farpa
⇁	arpão para a direita com farpa para baixo	arpão baixo direita farpa
⇂	arpão para baixo com farpa para a direita	arpão baixo direita farpa
⇃	arpão para baixo com farpa para a esquerda	arpão baixo esquerda farpa
⇄	seta para a direita sobre seta para a esquerda	cima direito dupla embaixo esquerda seta
⇅	setas apontando para cima e para baixo	apontar baixo cima indicar seta
⇆	setas apontando para a esquerda e para a direita	apontar direita esquerda indicar seta
⇇	setas paralelas para a esquerda	esquerda paralela seta
⇈	setas paralelas para cima	aumentando aumentar cima paralelas setas subindo subir
⇉	setas paralelas para a direita	direita paralelas setas
⇊	setas paralelas para baixo	baixo cair descendo descer diminuindo diminuir paralelas setas
⇋	arpão para a esquerda sobre arpão para a direita	arpão direita duplo esquerda
⇌	arpão para a direita sobre arpão para a esquerda	arpão direita duplo esquerda
⇍	seta dupla para a esquerda com traço	dupla esquerda seta traço
⇎	seta dupla bidirecional com traço	bidirecional dupla seta traço
⇏	seta dupla para a direita com traço	direita dupla seta traço
⇐	seta dupla para a esquerda	dupla esquerda seta
⇑	seta dupla para cima	cima dupla seta
⇒	seta dupla para a direita	direita dupla seta
⇓	seta dupla para baixo	baixo dupla seta
⇔	seta dupla bidirecional	bidirecional dupla seta
⇖	seta dupla para noroeste	dupla noroeste seta
⇗	seta dupla para nordeste	dupla nordeste seta
⇘	seta dupla para sudeste	dupla seta sudeste
⇙	seta dupla para sudoeste	dupla seta sudoeste
⇚	seta tripla para a esquerda	esquerda seta tripla
⇛	seta tripla para a direita	direita seta tripla
⇜	seta de rabisco para a esquerda	esquerda rabisco seta
⇝	seta de rabisco para a direita	direita rabisco seta
⇞	seta para cima com traço duplo	cima duplo seta traço
⇟	seta para baixo com traço duplo	baixo duplo seta traço
⇠	seta tracejada para a esquerda	esquerda seta tracejada
⇡	seta tracejada para cima	cima seta tracejada
⇢	seta tracejada para a direita	direita seta tracejada
⇣	seta tracejada para baixo	baixo seta tracejada
⇤	seta para a esquerda da barra	barra esquerda seta
⇥	seta para a direita da barra	barra direita seta
⇦	seta branca para a esquerda	branca esquerda seta
⇧	seta branca para cima	branca cima seta
⇨	seta branca para a direita	branca direita seta
⇩	seta branca para baixo	baixo branca seta
⇪	seta branca para cima da barra	barra branca cima seta
⇵	seta para baixo à esquerda da seta para cima	baixo cima seta
∀	para todos	para todos quantificador tudo universal
∂	diferencial parcial	diferencial parcial
∃	existe	existe
∅	conjunto vazio	conjunto matemática operador vazio
∆	delta	delta triângulo
∇	nabla	nabla triângulo
∈	elemento de	conjunto contém elemento elemento de membro
∉	não pertence	não pertence
∋	contém como membro	contém como membro elemento
∎	fim da prova	fim da prova halmos q.e.d. qed tombstone
∏	produto n-ário	lógica produto produto n-ário
∑	somatório n-ário	matemática n-ário somatório
−	sinal de menos	menos sinal subtração
∓	menos ou mais	menos ou mais
∕	barra de divisão	barra divisão
∗	operador de asterisco	asterisco estrela operador
∘	operador de anel	anel composição operador
∙	operador de marca de lista	lista marca operador
√	raiz quadrada	aritmética base quadrada radical radiciação raiz
∝	proporcional a	proporcional a
∞	sinal de infinito	infinito sinal
∟	ângulo direito	ângulo direito matemática
∠	ângulo	agudo ângulo
∣	divide	divide divisor
∥	paralelo	paralelo
∧	e lógico	e lógico
∩	interseção	conjunto interseção
∪	união	coleção conjunto união
∫	integral	cálculo integral
∬	integral duplo	cálculo duplo integral
∮	integral de contorno	contorno integral
∴	então	então lógica portanto
∵	porque	lógica porque
∶	razão	razão
∷	proporção	proporção
∼	operador de til	operador til
∽	til invertido	invertido til
∾	s preguiçoso invertido	invertido lógica negação preguiçoso s
≃	assintoticamente igual	assintota assintoticamente igual matemática
≅	aproximadamente igual	aproximadamente igual congruência igualdade isomorfismo matemática
≈	quase igual	aproximação aproximado quase quase igual
≌	tudo igual	igualdade matemática tudo igual
≒	aproximadamente igual à imagem	aproximadamente igual imagem
≖	anel em igual	anel igual igualdade matemática
≠	desigual	desigual desigualdade
≡	igual a	exato igual igual a triplo
≣	estritamente equivalente	equivalente estritamente igualdade matemática
≤	menor que ou igual a	desigual igual igual a menor que menos que
≥	maior que ou igual	desigual igual igual a maior que mais que
≦	menor que sobre igual	diferença diferente igual matemática menor que sobre
≧	maior que sobre igual	diferença diferente igual maior que matemática sobre
≪	muito menor que	diferença diferente matemática menor que muito
≫	muito maior que	diferença diferente maior que matemática muito
≬	entre	entre
≮	não menor que	diferente matemática menor que não
≯	não maior que	diferença maior que matemática não
≳	maior que ou equivalente	diferença diferente equivalente maior que matemática
≺	precede	conjunto matemática operador precede
≻	sucede	conjunto matemática operado sucede
⊁	não sucede	conjunto matemática não sucede operador
⊂	subconjunto de	conjunto subconjunto subconjunto de
⊃	superconjunto	conjunto matemática operador superconjunto
⊆	subconjunto de ou igual	igual subconjunto
⊇	superconjunto de ou igual	igual igualdade matemática superconjunto
⊕	mais em círculo	círculo mais
⊖	menos em círculo	círculo diferença erosão menos simétrica
⊗	vezes em círculo	círculo multiplicação produto tensor vezes
⊘	barra de divisão em círculo	barra círculo divisão matemática
⊙	operador de ponto em círculo	operador operador de ponto em círculo OU-Não-Exclusivo XNOR
⊚	operador de anel em círculo	anel círculo operador
⊛	operador de asterisco em círculo	asterisco círculo operador
⊞	mais em quadrado	mais matemática quadrado
⊟	menos em quadrado	matemática menos quadrado
⊥	contradição arbitrária	arbitrária contradição falso
⊮	não força	não força
⊰	precede em relação	conjunto em relação matemática operador precede
⊱	sucede em relação	conjunto em relação matemática operador sucede
⊶	original	original
⊹	matriz conjugada hermitiana	conjugada hermitiana matemática matriz quadrada
⊿	triângulo retângulo direito	direito matemática retângulo triângulo
⋁	ou lógico n-ário	disjunção lógica lógico n-ário ou
⋂	interseção n-ária	conjunto interseção matemática n-ária operador
⋃	união n-ária	conjunto matemática n-ária operador união
⋅	operador de ponto	operador ponto
⋆	operador de estrela	estrela operador
⋈	junção natural	binário junção natural operador
⋒	interseção dupla	conjunto dupla interseção matemática operador
⋘	muitíssimo menor que	diferença diferente matemática menor que muitíssimo
⋙	muitíssimo maior que	diferença diferente maior que matemática muitíssimo
⋭	não contém como subgrupo normal ou igual	grupos igual matemática não contém normal subgrupo teoria
⋮	reticências verticais	matemática reticências verticais
⋯	reticências horizontais a meio da linha	horizontais meio da linha reticências
⋰	reticências diagonais direitas para cima	cima diagonais direitas matemática reticências
⋱	reticências diagonais direitas para baixo	baixo diagonais direitas matemática reticências
⌚	relógio de pulso	hora relógio relógio de pulso tempo
⌛	ampulheta	ampulheta areia tempo
⌨	teclado	acessório computador digitação teclado
⏏	botão ejetar	botão ejetar ejetar
⏩	botão avançar	avançar botão avançar direita dupla flechas passar para a frente rápido seta seta dupla para a direita
⏪	botão de retroceder	botão de retroceder dupla esquerda retroceder seta seta dupla para a esquerda seta dupla para trás voltar
⏫	botão de avanço para cima	botão de avanço para cima dupla flechas para cima para cima seta seta dupla para cima
⏬	botão de avanço para baixo	botão de avanço para baixo flechas flechas para baixo para baixo retroceder rápido seta seta dupla para baixo
⏭	botão de próxima faixa	avançar botão de próxima faixa flechas duplas passar para frente próxima cena próxima faixa seta seta dupla para a direita
⏮	botão de faixa anterior	anterior botão de faixa anterior cena anterior faixa anterior flechas para esquerda seta seta dupla para a esquerda setas para a esquerda triângulo última faixa voltar
⏯	botão de reproduzir ou pausar	botão botão de reproduzir ou pausar direita pausar pause play reproduzir reproduzir ou pausar seta seta para a direita triângulo
⏰	despertador	alarme atrasada atrasado despertador hora horário relógio
⏱	cronômetro	cronômetro relógio tempo
⏲	relógio temporizador	cronômetro relógio relógio temporizador timer
⏳	ampulheta contando o tempo	ampulheta areia cheia contando em cima hora relógio tempo
⏸	botão pausar	barra botão pausar dupla pausado pausar pause vertical
⏹	botão parar	botão parar parar quadrado stop
⏺	botão gravar	botão círculo gravar
Ⓜ	círculo com a letra M	círculo círculo com a letra M letra M m
■	quadrado preenchido	preenchido quadrado
□	quadrado vazio	quadrado vazio
▢	quadrado vazio com cantos arredondados	arredondados cantos quadrado vazio
▣	quadrado vazio com quadrado preenchido	duplo preenchido quadrado vazio
▤	quadrado com linhas horizontais	dividido horizontais linhas quadrado
▥	quadrado com linhas verticais	dividido linhas quadrado verticais
▦	quadrado com linhas cruzadas ortogonais	cruzadas dividido linhas ortogonais quadrado
▧	quadrado com linhas do canto superior esquerdo para o canto inferior direito	canto direito esquerdo inferior linhas listrado quadrado superior
▨	quadrado com linhas do canto superior direito para o canto inferior esquerdo	canto direito dividido esquerdo inferior linhas quadrado superior
▩	quadrado com linhas cruzadas diagonais	cruzadas diagonais linhas quadrado
▪	quadrado preto pequeno	geométrico pequeno preto quadrado
▫	quadrado branco pequeno	branco geométrico pequeno quadrado
▬	retângulo preenchido	preenchido retângulo
▭	retângulo vazio	retângulo vazio
▮	retângulo vertical preenchido	preenchido retângulo vertical
▰	paralelogramo preenchido	paralelogramo preenchido
▲	triângulo preenchido apontando para cima	aumentar cima preenchido seta subir triângulo
△	triângulo vazio apontando para cima	apontando cima triângulo vazio
▴	triângulo pequeno preenchido apontando para cima	cima pequeno preenchido triângulo
▵	triângulo pequeno vazio apontando para cima	cima pequeno triângulo vazio
▶	botão reproduzir	botão reproduzir direita play reproduzir seta seta para a direita triângulo
▷	triângulo vazio apontando para a direita	direção direita triângulo vazio
▸	triângulo pequeno preenchido apontando para a direita	direita pequeno preenchido triângulo
▹	triângulo pequeno vazio apontando para a direita	direita pequeno triângulo vazio
►	ponteiro preenchido apontando para a direita	direita ponteiro preenchido
▻	ponteiro vazio apontando para a direita	direita ponteiro vazio
▼	triângulo preenchido apontando para baixo	baixo descer ponteiro preenchido seta triângulo
▽	triângulo vazio apontando para baixo	baixo triângulo vazio
▾	triângulo pequeno preenchido apontando para baixo	baixo pequeno preenchido triângulo
▿	triângulo pequeno vazio apontando para baixo	baixo pequeno triângulo vazio
◀	botão de voltar	botão de voltar esquerda seta seta para a esquerda triângulo voltar
◁	triângulo vazio apontando para a esquerda	direção esquerda triângulo vazio
◂	triângulo pequeno preenchido apontando para a esquerda	esquerda pequeno preenchido triângulo
◃	triângulo pequeno vazio apontando para a esquerda	esquerda pequeno triângulo vazio
◄	ponteiro preenchido apontando para a esquerda	esquerda ponteiro preenchido
◅	ponteiro vazio apontando para a esquerda	esquerda ponteiro vazio
◆	losango preenchido	losango preenchido
◇	losango vazio	losango vazio
◈	losango vazio com losango preenchido	diamante duplo losango preenchido vazio
◉	círculo vazio com círculo preenchido	círculo duplo preenchido vazio
◊	losango	diamante losango rombo
○	círculo vazio	anel círculo vazio
◌	círculo pontilhado	círculo pontilhado
◍	círculo com linhas verticais	círculo linhas verticais
◎	círculos concêntricos	círculos concêntricos
●	círculo preenchido	círculo preenchido
◐	círculo com a metade esquerda preenchida	círculo dividido esquerda metade preenchida
◑	círculo com a metade direita preenchida	círculo direita dividido metade preenchida
◒	círculo com a metade inferior preenchida	círculo dividido inferior metade preenchida
◓	círculo com a metade superior preenchida	círculo dividida metade preenchida superior
◔	círculo com quadrante superior direito preenchido	círculo direito preenchido quadrante quarto superior
◕	círculo preenchido exceto o quadrante superior esquerdo	círculo esquerdo exceto preenchido quadrante quarto superior
◖	metade esquerda do círculo preenchida	círculo esquerda meio metade preenchida
◗	metade direita do círculo preenchida	círculo direita meio metade preenchida
◘	marcador invertido	invertido marcador
◙	quadrado preenchido com círculo vazio	círculo preenchido quadrado vazio
◜	quarto de círculo superior esquerdo	arco círculo esquerdo quarto superior
◝	quarto de círculo superior direito	arco círculo direito quarto superior
◞	quarto de círculo inferior direito	arco círculo direito inferior quarto
◟	quarto de círculo inferior esquerdo	arco círculo esquerdo inferior quarto
◠	meio círculo superior	círculo meio superior
◡	meio círculo inferior	círculo inferior meio
◢	triângulo inferior direito preenchido	direito inferior preenchido triângulo
◣	triângulo inferior esquerdo preenchido	esquerdo inferior preenchido triângulo
◤	triângulo superior esquerdo preenchido	esquerdo preenchido superior triângulo
◥	triângulo superior direito preenchido	direito preenchido superior triângulo
◦	marcador vazio	marcador vazio
◯	círculo vazio grande	anel círculo grande vazio
◳	quadrado vazio com quadrante superior direito	direito quadrado quadrante superior vazio
◷	círculo vazio com quadrante superior direito	círculo direito quadrante superior vazio
◻	quadrado branco médio	geométrico quadrado quadrado branco médio
◼	quadrado preto médio	geométrico quadrado quadrado preto médio
◽	quadrado branco médio menor	branco geométrico quadrado quadrado branco médio menor
◾	quadrado preto médio menor	geométrico preto quadrado quadrado preto médio menor
◿	triângulo inferior direito	direito inferior triângulo
☀	sol	clima dia claro raios sol solar tempo
☁	nuvem	clima nuvem
☂	guarda-chuva	acessório chuva clima guarda-chuva sombrinha aberta
☃	boneco de neve	boneco clima frio inverno neve
☄	cometa	cometa espaço estrela cadente meteoro satélite
☎	telefone no gancho	gancho telefone telefone no gancho
☑	caixa de seleção marcada com tique	✓ caixa caixa de seleção marcada com tique check feito marca de verificação marca de verificação cinza verificação
☔	sombrinha na chuva	acessório chuva clima gotas guarda-chuva sombrinha
☕	café	café cafeína cafezinho chá inverno quente
☘	trevo	Irlanda irlandês planta trevo trevo de três folhas
☝	indicador apontando para cima	dedo dedo apontando para cima eu indicador indicador apontando para cima mão
☝🏻	indicador apontando para cima: pele clara	dedo dedo apontando para cima eu indicador indicador apontando para cima mão pele clara
☝🏼	indicador apontando para cima: pele morena clara	dedo dedo apontando para cima eu indicador indicador apontando para cima mão pele morena clara
☝🏽	indicador apontando para cima: pele morena	dedo dedo apontando para cima eu indicador indicador apontando para cima mão pele morena
☝🏾	indicador apontando para cima: pele morena escura	dedo dedo apontando para cima eu indicador indicador apontando para cima mão pele morena escura
☝🏿	indicador apontando para cima: pele escura	dedo dedo apontando para cima eu indicador indicador apontando para cima mão pele escura
☠	caveira e ossos cruzados	caveira morte ossos ossos cruzados pirata
☢	radioativo	perigo radiação radiativo radioativo símbolo sinal
☣	risco biológico	biológico ciência perigo resíduos resíduos biológicos risco
☦	cruz ortodoxa	cristão cruz cruz ortodoxa religião
☪	estrela e lua crescente	estrela e lua crescente islã muçulmano religião símbolo islã
☮	símbolo da paz	paz símbolo símbolo da paz
☯	yin yang	religião tao taoista taoistas yang yin yin-yang
☸	roda do Dharma	budista dharma religião roda roda do Dharma
☹	rosto descontente	decepção decepcionado descontente insatisfeito rosto rosto de desaprovação triste
☺	rosto sorridente	corada corado relaxado rosto rosto sorrindo rosto sorrindo não preenchido sorridente sorriso
♀	símbolo de feminino	feminino mulher símbolo de feminino
♂	símbolo de masculino	homem masculino símbolo de masculino
♈	signo de Áries	Áries carneiro signo de Áries zodíaco
♉	signo de Touro	boi signo de Touro touro zodíaco
♊	signo de Gêmeos	gêmeos signo de Gêmeos zodíaco
♋	signo de Câncer	câncer caranguejo signo de Câncer zodíaco
♌	signo de Leão	leão signo de Leão zodíaco
♍	signo de Virgem	signo de Virgem virgem zodíaco
♎	signo de Libra	balança justiça libra signo de Libra signo de Virgem zodíaco
♏	signo de Escorpião	escorpião signo de Escorpião zodíaco
♐	signo de Sagitário	arqueiro sagitário signo de Sagitário zodíaco
♑	signo de Capricórnio	cabra capricórnio signo de Capricórnio zodíaco
♒	signo de Aquário	água aquário signo de Aquário zodíaco
♓	signo de Peixes	peixes signo de Peixes zodíaco
♟	peão de xadrez	peão peão de xadrez truque xadrez
♠	naipe de espadas	baralho carta espadas jogo naipe naipe de espadas
♣	naipe de paus	baralho carta jogo naipe naipe de paus paus
♥	naipe de copas	baralho carta copas jogo naipe s2
♦	naipe de ouros	baralho carta jogo naipe naipe de ouros ouro
♨	chamas	calor chamas fogo fumaça quente
♪	colcheia	colcheia música nota
♭	bemol	bemol música nota
♯	sustenido	dièse diesis música nota sustenido
♻	símbolo de reciclagem	reciclagem reclicar símbolo de reciclagem símbolo de reciclagem sólido universal sinal
♾	infinito	eternidade ilimitado infinito universal
♿	símbolo de cadeira de rodas	acesso cadeira rodas símbolo sinal
⚒	martelo e picareta	ferramenta geologia martelo picareta
⚓	âncora	âncora marinha navegar sinal
⚔	espadas cruzadas	arma batalha cruzadas espadas guerra
⚕	símbolo da medicina	bastão de asclépio esculápio medicina símbolo símbolo da medicina
⚖	balança	balança ferramenta justiça libra peso zodíaco
⚗	alambique	alambique ferramenta química
⚙	engrenagem	engrenagem ferramenta
⚛	símbolo de átomo	ateísmo ateu átomo símbolo de átomo símbolo do ateísmo
⚜	flor-de-lis	cavaleiros flor-de-lis símbolo
⚠	aviso	atenção aviso cuidado sinal
⚡	alta tensão	alta eletricidade natureza perigo relâmpago sinal tensão
⚧	símbolo transgênero	símbolo transgênero transgênero
⚪	círculo branco	branco círculo geométrico
⚫	círculo preto	círculo geométrico preto
⚰	caixão	caixão caixão funerário funeral morte velório
⚱	urna funerária	cinzas funeral morte urna urna funerária
⚽	bola de futebol	bola futebol jogar
⚾	bola de beisebol	beisebol bola esportes
⛄	boneco de neve sem neve	boneco frio inverno neve
⛅	sol por trás das nuvens	clima nublado nuvem sol
⛈	chuva com trovão	chuva clima nuvem relâmpago temporal trovão
⛎	signo de Ofiúco	cobra Ofiúco Ophiuchus serpente signo de Ofiúco zodíaco
⛏	picareta	ferramenta mineração picareta
⛑	capacacete de socorrista	ajuda branca capacete cruz primeiros resgate rosto salvamento socorrista socorros vermelho
⛓	correntes	corrente metal
⛓‍💥	corrente quebrada	algema corrente liberdade quebrada quebrando quebrar
⛔	entrada proibida	entrada entre não placa proibida proibido sinal trânsito
⛩	santuário japonês	japonês oriental religião santuário xintoísmo
⛪	igreja	capela cristã cristão igreja missa prédio religião
⛰	montanha	montanha natureza
⛱	guarda-sol	chuva clima guarda-sol praia sol sombra sombrinha
⛲	fonte	água chafariz fonte praça
⛳	bandeira no buraco	bandeira buraco esporte golfe
⛴	balsa	balsa barco ferry ferry boat ferry-boat navegar
⛵	barco a vela	barco iate navegar oceano praia resort vela
⛷	esquiador	esporte esqui esquiador frio neve
⛸	patins de gelo	gelo patinação patins
⛹	pessoa jogando basquete	arremesso atleta basquete bater bola bola cesta esporte jogador lance livre
⛹‍♀	mulher jogando basquete	basketball basquete bola esporte garota jogadora jogo menina mulher
⛹‍♂	homem jogando basquete	basquete bola esporte homem homem jogando basquete
⛹🏻	pessoa jogando basquete: pele clara	arremesso atleta basquete bater bola bola cesta esporte jogador lance livre pele clara
⛹🏻‍♀	mulher jogando basquete: pele clara	basketball basquete bola esporte garota jogadora jogo menina mulher pele clara
⛹🏻‍♂	homem jogando basquete: pele clara	basquete bola esporte homem homem jogando basquete pele clara
⛹🏼	pessoa jogando basquete: pele morena clara	arremesso atleta basquete bater bola bola cesta esporte jogador lance livre pele morena clara
⛹🏼‍♀	mulher jogando basquete: pele morena clara	basketball basquete bola esporte garota jogadora jogo menina mulher pele morena clara
⛹🏼‍♂	homem jogando basquete: pele morena clara	basquete bola esporte homem homem jogando basquete pele morena clara
⛹🏽	pessoa jogando basquete: pele morena	arremesso atleta basquete bater bola bola cesta esporte jogador lance livre pele morena
⛹🏽‍♀	mulher jogando basquete: pele morena	basketball basquete bola esporte garota jogadora jogo menina mulher pele morena
⛹🏽‍♂	homem jogando basquete: pele morena	basquete bola esporte homem homem jogando basquete pele morena
⛹🏾	pessoa jogando basquete: pele morena escura	arremesso atleta basquete bater bola bola cesta esporte jogador lance livre pele morena escura
⛹🏾‍♀	mulher jogando basquete: pele morena escura	basketball basquete bola esporte garota jogadora jogo menina mulher pele morena escura
⛹🏾‍♂	homem jogando basquete: pele morena escura	basquete bola esporte homem homem jogando basquete pele morena escura
⛹🏿	pessoa jogando basquete: pele escura	arremesso atleta basquete bater bola bola cesta esporte jogador lance livre pele escura
⛹🏿‍♀	mulher jogando basquete: pele escura	basketball basquete bola esporte garota jogadora jogo menina mulher pele escura
⛹🏿‍♂	homem jogando basquete: pele escura	basquete bola esporte homem homem jogando basquete pele escura
⛺	barraca	acampamento acampar barraca
⛽	posto de gasolina	abastecer álcool bomba combustível gasolina posto
✂	tesoura	aberta cortar ferramenta tesoura
✅	marca de seleção branca	✓ botão check completo feito marca marca de seleção branca marca de verificação marca de verificação grande verificação verificado
✈	avião	aéreo avião veículo viajar voar voo
✉	envelope	carta correspondência e-mail email envelope
✊	punho levantado	pedra punho punho erguido punho levantado solidariedade
✊🏻	punho levantado: pele clara	pedra pele clara punho punho erguido punho levantado solidariedade
✊🏼	punho levantado: pele morena clara	pedra pele morena clara punho punho erguido punho levantado solidariedade
✊🏽	punho levantado: pele morena	pedra pele morena punho punho erguido punho levantado solidariedade
✊🏾	punho levantado: pele morena escura	pedra pele morena escura punho punho erguido punho levantado solidariedade
✊🏿	punho levantado: pele escura	pedra pele escura punho punho erguido punho levantado solidariedade
✋	mão levantada	5 cinco erguida high five levantada mão papel pare toca aqui
✋🏻	mão levantada: pele clara	5 cinco erguida high five levantada mão papel pare pele clara toca aqui
✋🏼	mão levantada: pele morena clara	5 cinco erguida high five levantada mão papel pare pele morena clara toca aqui
✋🏽	mão levantada: pele morena	5 cinco erguida high five levantada mão papel pare pele morena toca aqui
✋🏾	mão levantada: pele morena escura	5 cinco erguida high five levantada mão papel pare pele morena escura toca aqui
✋🏿	mão levantada: pele escura	5 cinco erguida high five levantada mão papel pare pele escura toca aqui
✌	mão em V de vitória	beleza mão paz sim V de vitória vitória
✌🏻	mão em V de vitória: pele clara	beleza mão paz pele clara sim V de vitória vitória
✌🏼	mão em V de vitória: pele morena clara	beleza mão paz pele morena clara sim V de vitória vitória
✌🏽	mão em V de vitória: pele morena	beleza mão paz pele morena sim V de vitória vitória
✌🏾	mão em V de vitória: pele morena escura	beleza mão paz pele morena escura sim V de vitória vitória
✌🏿	mão em V de vitória: pele escura	beleza mão paz pele escura sim V de vitória vitória
✍	escrevendo à mão	caneta escrevendo escrevendo à mão mão
✍🏻	escrevendo à mão: pele clara	caneta escrevendo escrevendo à mão mão pele clara
✍🏼	escrevendo à mão: pele morena clara	caneta escrevendo escrevendo à mão mão pele morena clara
✍🏽	escrevendo à mão: pele morena	caneta escrevendo escrevendo à mão mão pele morena
✍🏾	escrevendo à mão: pele morena escura	caneta escrevendo escrevendo à mão mão pele morena escura
✍🏿	escrevendo à mão: pele escura	caneta escrevendo escrevendo à mão mão pele escura
✏	lápis	lápis
✒	ponta de caneta tinteiro	caneta ponta preto tinta tinteiro
✔	marca de seleção	✓ check feito marca marca de seleção marca de verificação simples marcar selecionar verificação
✖	sinal de multiplicação	× cancelar multiplicação multiplicar sinal de multiplicação X x de multiplicação X preto
✝	cruz latina	cristão cruz cruz latina religião
✡	estrela de Davi	davi estrela estrela de Davi judaico judeu religião
✨	brilhos	* brilhantes brilhos estrelas faíscas mágica
✳	asterisco de oito pontas	* asterisco asterisco de oito pontas estrela
✴	estrela de oito pontas	* estrela estrela de oito pontas oito pontas
❄	floco de neve	clima floco floco de neve frio neve
❇	faísca	* cruz faísca
❌	xis	× cancelar multiplicação multiplicar vermelho X xis
❎	botão de xis	× botão com x botão de caixa com X botão de xis marcado multiplicar quadrado x x em um quadrado verde x verde
❓	ponto de interrogação vermelho	? interrogação pergunta ponto ponto de interrogação ponto de interrogação vermelho pontuação sinal
❔	ponto de interrogação branco	? delineado interrogação pergunta ponto de interrogação branco pontuação sinal
❕	ponto de exclamação branco	! delineado exclamação mark ponto ponto de exclamação branco pontuação sinal
❗	ponto de exclamação vermelho	! exclamação ponto de exclamação ponto de exclamação vermelho pontuação
❣	exclamação de coração	amor coração exclamação pontuação s2 sinal
❤	coração vermelho	amor coração coração vermelho s2
❤‍🔥	coração em chamas	amor chamas coração coração em chamas coração sagrado fogo luxúria
❤‍🩹	coração remendado	bem bom coração remendado curando mais saudável melhorando recuperação
➕	símbolo de adição	+ cruz mais matemática símbolo de adição sinal sinal de maior sinal de mais somar
➖	símbolo de subtração	- − diminuir matemática menos símbolo de subtração sinal sinal de menos travessão
➗	símbolo de divisão	÷ dividir divisão matemática símbolo de divisão sinal sinal de divisão sinal de divisão grande
➡	seta para a direita	direção direita flecha leste seta seta para a direita
➰	laço encaracolado	laço encaracolado loop onda ondulado volta
➿	loop encaracolado duas vezes	duas vezes duplo encaradolado loop loop encaracolado duas vezes onda ondulado
⤴	seta para a direita curvada para cima	curva flecha seta seta curva de baixo para cima seta para a direita curvada para cima seta para cima
⤵	seta para a direita curvada para baixo	curva embaixo flecha seta curva de cima para baixo seta para a direita curvada para baixo seta para baixo
⨧	mais com dois subscrito	dois mais subscrito
⨯	produto vetorial	produto vetorial
⨼	produto interior	interior produto
⩣	ou lógico com duas barras subscritas	barras duplo lógico ou subscritas
⩽	menor que ou igual inclinado	igual inclinado menor que
⪍	menor que acima de similar ou igual	igual menor que similar
⪚	igual de duas linhas ou maior que	diferença diferente duplas igual linhas maior que matemática
⪺	sucede acima de não quase igual	igual não quase sucede
⬅	seta para a esquerda	atrás direção esquerda flecha oeste seta voltar
⬆	seta para cima	cardinal direção norte seta seta para cima
⬇	seta para baixo	abaixo baixo cardinal direção embaixo flecha seta sul
⬛	quadrado preto grande	geométrico preto quadrado quadrado preto grande
⬜	quadrado branco grande	geométrico quadrado quadrado branco grande
⭐	estrela branca média	amarela astronomia estrela
⭕	círculo grande oco	aro círculo círculo grande oco círculo vermelho vazio grande o vermelho
、	vírgula ideográfica	ideográfica vírgula
。	ponto ideográfico	final ideográfico ponto
〈	colchete angular de abertura	abertura angular chevron colchete esquerdo seta
〉	colchete angular de fechamento	angular chevron colchete direito fechamento seta
《	colchete angular duplo de abertura	abertura angular chevron colchete duplo
》	colchete angular duplo de fechamento	angular chevron colchete duplo fechamento
「	parêntese japonês kagikakko de abertura	abertura japonês kagikakko parêntese
」	parêntese japonês kagikakko de fechamento	fechamento japonês kagikakko parêntese
『	parêntese kagikakko duplo de abertura	abertura duplo japonês kagikakko parêntese
』	parêntese kagikakko duplo de fechamento	duplo fechamento japonês kagikakko parêntese
【	colchete lenticular preto de abertura	abertura colchete lenticular preto
】	colchete lenticular preto de fechamento	colchete fechamento lenticular preto
〔	colchete casco de tartaruga de abertura	abertura casco casco de tartaruga colchete
〕	colchete casco de tartaruga de fechamento	casco casco de tartaruga colchete fechamento
〖	colchete lenticular branco de abertura	abertura branco colchete lenticular
〗	colchete lenticular branco de fechamento	branco colchete fechamento lenticular
〰	travessão ondulado	onda ondulado pontuação travessão
〽	sinal japonês indicando início de música	canto japonês símbolo japonês de canto sinal japonês indicando início de música
・	ponto mediano katakana	intercalar katakana mediano ponto
㊗	botão japonês de “parabéns”	botão ideograma japonês parabéns
㊙	botão japonês de “segredo”	botão ideograma japonês segredo
﷼	rial	moeda rial
🀄	dragão vermelho de mahjong	dragão jogo mahjong peça vermelho
🃏	curinga	baralho carta coringa curinga jogo joker
🅰	botão A (tipo sanguíneo)	A botão A (tipo sanguíneo) sangue tipo A tipo sanguíneo tipo sanguíneo A
🅱	botão B (tipo sanguíneo)	B botão B (tipo sanguíneo) sangue tipo B tipo sanguíneo tipo sanguíneo B
🅾	botão O (tipo sanguíneo)	botão O (tipo sanguíneo) O sangue tipo O tipo sanguíneo tipo sanguíneo O
🅿	botão P	botão P estacionamento estacionar garagem de carros
🆎	botão AB (tipo sanguíneo)	AB botão AB (tipo sanguíneo) sangue tipo AB tipo sanguíneo tipo sanguíneo AB
🆑	botão CL	botão CL cl CL limpar símbolo do CL
🆒	botão "COOL"	botão "COOL" botão cool cool legal símbolo “cool”
🆓	botão "FREE"	botão "FREE" free grátis gratuito símbolo símbolo “Free”
🆔	botão ID	botão ID ID identidade símbolo símbolo “ID”
🆕	botão "NEW"	botão "NEW" new Novo símbolo
🆖	botão NG	botão NG NG símbolo símbolo “NG”
🆗	botão OK	botão OK ok sim símbolo “OK”
🆘	botão SOS	Ajuda botão SOS símbolo símbolo “SOS” Socorro SOS
🆙	botão "UP!"	botão "UP!" para cima símbolo símbolo “UP!” up UP!
🆚	botão VS	botão vs botão VS símbolo símbolo “vs” versus vs
🇦🇨	bandeira: Ilha de Ascensão	bandeira
🇦🇩	bandeira: Andorra	bandeira
🇦🇪	bandeira: Emirados Árabes Unidos	bandeira
🇦🇫	bandeira: Afeganistão	bandeira
🇦🇬	bandeira: Antígua e Barbuda	bandeira
🇦🇮	bandeira: Anguila	bandeira
🇦🇱	bandeira: Albânia	bandeira
🇦🇲	bandeira: Armênia	bandeira
🇦🇴	bandeira: Angola	bandeira
🇦🇶	bandeira: Antártida	bandeira
🇦🇷	bandeira: Argentina	bandeira
🇦🇸	bandeira: Samoa Americana	bandeira
🇦🇹	bandeira: Áustria	bandeira
🇦🇺	bandeira: Austrália	bandeira
🇦🇼	bandeira: Aruba	bandeira
🇦🇽	bandeira: Ilhas Aland	bandeira
🇦🇿	bandeira: Azerbaijão	bandeira
🇧🇦	bandeira: Bósnia e Herzegovina	bandeira
🇧🇧	bandeira: Barbados	bandeira
🇧🇩	bandeira: Bangladesh	bandeira
🇧🇪	bandeira: Bélgica	bandeira
🇧🇫	bandeira: Burquina Faso	bandeira
🇧🇬	bandeira: Bulgária	bandeira
🇧🇭	bandeira: Barein	bandeira
🇧🇮	bandeira: Burundi	bandeira
🇧🇯	bandeira: Benin	bandeira
🇧🇱	bandeira: São Bartolomeu	bandeira
🇧🇲	bandeira: Bermudas	bandeira
🇧🇳	bandeira: Brunei	bandeira
🇧🇴	bandeira: Bolívia	bandeira
🇧🇶	bandeira: Países Baixos Caribenhos	bandeira
🇧🇷	bandeira: Brasil	bandeira
🇧🇸	bandeira: Bahamas	bandeira
🇧🇹	bandeira: Butão	bandeira
🇧🇻	bandeira: Ilha Bouvet	bandeira
🇧🇼	bandeira: Botsuana	bandeira
🇧🇾	bandeira: Bielorrússia	bandeira
🇧🇿	bandeira: Belize	bandeira
🇨🇦	bandeira: Canadá	bandeira
🇨🇨	bandeira: Ilhas Cocos (Keeling)	bandeira
🇨🇩	bandeira: Congo - Kinshasa	bandeira
🇨🇫	bandeira: República Centro-Africana	bandeira
🇨🇬	bandeira: República do Congo	bandeira
🇨🇭	bandeira: Suíça	bandeira
🇨🇮	bandeira: Costa do Marfim	bandeira
🇨🇰	bandeira: Ilhas Cook	bandeira
🇨🇱	bandeira: Chile	bandeira
🇨🇲	bandeira: Camarões	bandeira
🇨🇳	bandeira: China	bandeira
🇨🇴	bandeira: Colômbia	bandeira
🇨🇵	bandeira: Ilha de Clipperton	bandeira
🇨🇶	bandeira: Sark	bandeira
🇨🇷	bandeira: Costa Rica	bandeira
🇨🇺	bandeira: Cuba	bandeira
🇨🇻	bandeira: Cabo Verde	bandeira
🇨🇼	bandeira: Curaçao	bandeira
🇨🇽	bandeira: Ilha Christmas	bandeira
🇨🇾	bandeira: Chipre	bandeira
🇨🇿	bandeira: Tchéquia	bandeira
🇩🇪	bandeira: Alemanha	bandeira
🇩🇬	bandeira: Diego Garcia	bandeira
🇩🇯	bandeira: Djibuti	bandeira
🇩🇰	bandeira: Dinamarca	bandeira
🇩🇲	bandeira: Dominica	bandeira
🇩🇴	bandeira: República Dominicana	bandeira
🇩🇿	bandeira: Argélia	bandeira
🇪🇦	bandeira: Ceuta e Melilla	bandeira
🇪🇨	bandeira: Equador	bandeira
🇪🇪	bandeira: Estônia	bandeira
🇪🇬	bandeira: Egito	bandeira
🇪🇭	bandeira: Saara Ocidental	bandeira
🇪🇷	bandeira: Eritreia	bandeira
🇪🇸	bandeira: Espanha	bandeira
🇪🇹	bandeira: Etiópia	bandeira
🇪🇺	bandeira: União Europeia	bandeira
🇫🇮	bandeira: Finlândia	bandeira
🇫🇯	bandeira: Fiji	bandeira
🇫🇰	bandeira: Ilhas Malvinas	bandeira
🇫🇲	bandeira: Micronésia	bandeira
🇫🇴	bandeira: Ilhas Faroé	bandeira
🇫🇷	bandeira: França	bandeira
🇬🇦	bandeira: Gabão	bandeira
🇬🇧	bandeira: Reino Unido	bandeira
🇬🇩	bandeira: Granada	bandeira
🇬🇪	bandeira: Geórgia	bandeira
🇬🇫	bandeira: Guiana Francesa	bandeira
🇬🇬	bandeira: Guernsey	bandeira
🇬🇭	bandeira: Gana	bandeira
🇬🇮	bandeira: Gibraltar	bandeira
🇬🇱	bandeira: Groenlândia	bandeira
🇬🇲	bandeira: Gâmbia	bandeira
🇬🇳	bandeira: Guiné	bandeira
🇬🇵	bandeira: Guadalupe	bandeira
🇬🇶	bandeira: Guiné Equatorial	bandeira
🇬🇷	bandeira: Grécia	bandeira
🇬🇸	bandeira: Ilhas Geórgia do Sul e Sandwich do Sul	bandeira
🇬🇹	bandeira: Guatemala	bandeira
🇬🇺	bandeira: Guam	bandeira
🇬🇼	bandeira: Guiné-Bissau	bandeira
🇬🇾	bandeira: Guiana	bandeira
🇭🇰	bandeira: Hong Kong, RAE da China	bandeira
🇭🇲	bandeira: Ilhas Heard e McDonald	bandeira
🇭🇳	bandeira: Honduras	bandeira
🇭🇷	bandeira: Croácia	bandeira
🇭🇹	bandeira: Haiti	bandeira
🇭🇺	bandeira: Hungria	bandeira
🇮🇨	bandeira: Ilhas Canárias	bandeira
🇮🇩	bandeira: Indonésia	bandeira
🇮🇪	bandeira: Irlanda	bandeira
🇮🇱	bandeira: Israel	bandeira
🇮🇲	bandeira: Ilha de Man	bandeira
🇮🇳	bandeira: Índia	bandeira
🇮🇴	bandeira: Território Britânico do Oceano Índico	bandeira
🇮🇶	bandeira: Iraque	bandeira
🇮🇷	bandeira: Irã	bandeira
🇮🇸	bandeira: Islândia	bandeira
🇮🇹	bandeira: Itália	bandeira
🇯🇪	bandeira: Jersey	bandeira
🇯🇲	bandeira: Jamaica	bandeira
🇯🇴	bandeira: Jordânia	bandeira
🇯🇵	bandeira: Japão	bandeira
🇰🇪	bandeira: Quênia	bandeira
🇰🇬	bandeira: Quirguistão	bandeira
🇰🇭	bandeira: Camboja	bandeira
🇰🇮	bandeira: Quiribati	bandeira
🇰🇲	bandeira: Comores	bandeira
🇰🇳	bandeira: São Cristóvão e Névis	bandeira
🇰🇵	bandeira: Coreia do Norte	bandeira
🇰🇷	bandeira: Coreia do Sul	bandeira
🇰🇼	bandeira: Kuwait	bandeira
🇰🇾	bandeira: Ilhas Cayman	bandeira
🇰🇿	bandeira: Cazaquistão	bandeira
🇱🇦	bandeira: Laos	bandeira
🇱🇧	bandeira: Líbano	bandeira
🇱🇨	bandeira: Santa Lúcia	bandeira
🇱🇮	bandeira: Liechtenstein	bandeira
🇱🇰	bandeira: Sri Lanka	bandeira
🇱🇷	bandeira: Libéria	bandeira
🇱🇸	bandeira: Lesoto	bandeira
🇱🇹	bandeira: Lituânia	bandeira
🇱🇺	bandeira: Luxemburgo	bandeira
🇱🇻	bandeira: Letônia	bandeira
🇱🇾	bandeira: Líbia	bandeira
🇲🇦	bandeira: Marrocos	bandeira
🇲🇨	bandeira: Mônaco	bandeira
🇲🇩	bandeira: Moldávia	bandeira
🇲🇪	bandeira: Montenegro	bandeira
🇲🇫	bandeira: São Martinho	bandeira
🇲🇬	bandeira: Madagascar	bandeira
🇲🇭	bandeira: Ilhas Marshall	bandeira
🇲🇰	bandeira: Macedônia do Norte	bandeira
🇲🇱	bandeira: Mali	bandeira
🇲🇲	bandeira: Mianmar (Birmânia)	bandeira
🇲🇳	bandeira: Mongólia	bandeira
🇲🇴	bandeira: Macau, RAE da China	bandeira
🇲🇵	bandeira: Ilhas Marianas do Norte	bandeira
🇲🇶	bandeira: Martinica	bandeira
🇲🇷	bandeira: Mauritânia	bandeira
🇲🇸	bandeira: Montserrat	bandeira
🇲🇹	bandeira: Malta	bandeira
🇲🇺	bandeira: Maurício	bandeira
🇲🇻	bandeira: Maldivas	bandeira
🇲🇼	bandeira: Malaui	bandeira
🇲🇽	bandeira: México	bandeira
🇲🇾	bandeira: Malásia	bandeira
🇲🇿	bandeira: Moçambique	bandeira
🇳🇦	bandeira: Namíbia	bandeira
🇳🇨	bandeira: Nova Caledônia	bandeira
🇳🇪	bandeira: Níger	bandeira
🇳🇫	bandeira: Ilha Norfolk	bandeira
🇳🇬	bandeira: Nigéria	bandeira
🇳🇮	bandeira: Nicarágua	bandeira
🇳🇱	bandeira: Países Baixos	bandeira
🇳🇴	bandeira: Noruega	bandeira
🇳🇵	bandeira: Nepal	bandeira
🇳🇷	bandeira: Nauru	bandeira
🇳🇺	bandeira: Niue	bandeira
🇳🇿	bandeira: Nova Zelândia	bandeira
🇴🇲	bandeira: Omã	bandeira
🇵🇦	bandeira: Panamá	bandeira
🇵🇪	bandeira: Peru	bandeira
🇵🇫	bandeira: Polinésia Francesa	bandeira
🇵🇬	bandeira: Papua-Nova Guiné	bandeira
🇵🇭	bandeira: Filipinas	bandeira
🇵🇰	bandeira: Paquistão	bandeira
🇵🇱	bandeira: Polônia	bandeira
🇵🇲	bandeira: São Pedro e Miquelão	bandeira
🇵🇳	bandeira: Ilhas Pitcairn	bandeira
🇵🇷	bandeira: Porto Rico	bandeira
🇵🇸	bandeira: Territórios palestinos	bandeira
🇵🇹	bandeira: Portugal	bandeira
🇵🇼	bandeira: Palau	bandeira
🇵🇾	bandeira: Paraguai	bandeira
🇶🇦	bandeira: Catar	bandeira
🇷🇪	bandeira: Reunião	bandeira
🇷🇴	bandeira: Romênia	bandeira
🇷🇸	bandeira: Sérvia	bandeira
🇷🇺	bandeira: Rússia	bandeira
🇷🇼	bandeira: Ruanda	bandeira
🇸🇦	bandeira: Arábia Saudita	bandeira
🇸🇧	bandeira: Ilhas Salomão	bandeira
🇸🇨	bandeira: Seicheles	bandeira
🇸🇩	bandeira: Sudão	bandeira
🇸🇪	bandeira: Suécia	bandeira
🇸🇬	bandeira: Singapura	bandeira
🇸🇭	bandeira: Santa Helena	bandeira
🇸🇮	bandeira: Eslovênia	bandeira
🇸🇯	bandeira: Svalbard e Jan Mayen	bandeira
🇸🇰	bandeira: Eslováquia	bandeira
🇸🇱	bandeira: Serra Leoa	bandeira
🇸🇲	bandeira: San Marino	bandeira
🇸🇳	bandeira: Senegal	bandeira
🇸🇴	bandeira: Somália	bandeira
🇸🇷	bandeira: Suriname	bandeira
🇸🇸	bandeira: Sudão do Sul	bandeira
🇸🇹	bandeira: São Tomé e Príncipe	bandeira
🇸🇻	bandeira: El Salvador	bandeira
🇸🇽	bandeira: Sint Maarten	bandeira
🇸🇾	bandeira: Síria	bandeira
🇸🇿	bandeira: Essuatíni	bandeira
🇹🇦	bandeira: Tristão da Cunha	bandeira
🇹🇨	bandeira: Ilhas Turcas e Caicos	bandeira
🇹🇩	bandeira: Chade	bandeira
🇹🇫	bandeira: Territórios Franceses do Sul	bandeira
🇹🇬	bandeira: Togo	bandeira
🇹🇭	bandeira: Tailândia	bandeira
🇹🇯	bandeira: Tadjiquistão	bandeira
🇹🇰	bandeira: Tokelau	bandeira
🇹🇱	bandeira: Timor-Leste	bandeira
🇹🇲	bandeira: Turcomenistão	bandeira
🇹🇳	bandeira: Tunísia	bandeira
🇹🇴	bandeira: Tonga	bandeira
🇹🇷	bandeira: Turquia	bandeira
🇹🇹	bandeira: Trinidad e Tobago	bandeira
🇹🇻	bandeira: Tuvalu	bandeira
🇹🇼	bandeira: Taiwan	bandeira
🇹🇿	bandeira: Tanzânia	bandeira
🇺🇦	bandeira: Ucrânia	bandeira
🇺🇬	bandeira: Uganda	bandeira
🇺🇲	bandeira: Ilhas Menores Distantes dos EUA	bandeira
🇺🇳	bandeira: Nações Unidas	bandeira
🇺🇸	bandeira: Estados Unidos	bandeira
🇺🇾	bandeira: Uruguai	bandeira
🇺🇿	bandeira: Uzbequistão	bandeira
🇻🇦	bandeira: Cidade do Vaticano	bandeira
🇻🇨	bandeira: São Vicente e Granadinas	bandeira
🇻🇪	bandeira: Venezuela	bandeira
🇻🇬	bandeira: Ilhas Virgens Britânicas	bandeira
🇻🇮	bandeira: Ilhas Virgens Americanas	bandeira
🇻🇳	bandeira: Vietnã	bandeira
🇻🇺	bandeira: Vanuatu	bandeira
🇼🇫	bandeira: Wallis e Futuna	bandeira
🇼🇸	bandeira: Samoa	bandeira
🇽🇰	bandeira: Kosovo	bandeira
🇾🇪	bandeira: Iêmen	bandeira
🇾🇹	bandeira: Mayotte	bandeira
🇿🇦	bandeira: África do Sul	bandeira
🇿🇲	bandeira: Zâmbia	bandeira
🇿🇼	bandeira: Zimbábue	bandeira
🈁	botão japonês de “aqui”	aqui botão japonês katakana
🈂	botão japonês de “taxa de serviço”	botão cobrança japonês katakana serviço
🈚	botão japonês de “gratuito”	botão gratuito ideograma japonês
🈯	botão japonês de “reservado”	botão ideograma japonês reservado
🈲	botão japonês de “proibido”	botão ideograma japonês proibido
🈳	botão japonês de “vago”	botão ideograma japonês vago
🈴	botão japonês de “nota mínima”	botão ideograma japonês mínima nota
🈵	botão japonês de “sem vagas”	botão ideograma japonês sem vagas
🈶	botão japonês de “não gratuito”	botão grátis ideograma isento japonês não taxa
🈷	botão japonês de “quantidade mensal”	botão ideograma japonês mensal quantidade valor
🈸	botão japonês de “aplicação”	aplicação aplicativo botão ideograma japonês
🈹	botão japonês de “desconto”	botão desconto ideograma japonês
🈺	botão japonês de “aberto para negócios”	aberto botão ideograma japonês negócios
🉐	botão japonês de “barganha”	barganha botão ideograma japonês promoção
🉑	botão japonês de “aceitável”	aceitável botão ideograma japonês
🌀	ciclone	ciclone clima espiral furacão tonto twister zonzo
🌁	enevoado	bruma cerração enevoado neblina névoa nevoeiro
🌂	guarda-chuva fechado	chuva chuvoso guarda-chuva guarda-chuva fechado
🌃	noite estrelada	cidade à noite estrelas noite noite estrelada prédios
🌄	aurora sobre montanhas	aurora sobre montanhas montanha nascer do sol sobre as montanhas sol da manhã
🌅	aurora sobre água	amanhecer aurora aurora sobre água natureza oceano rio sol sol da manhã sol nascendo
🌆	cidade ao anoitecer	anoitecer cidade cidade ao anoitecer noite paisagem pôr do sol prédio
🌇	pôr do sol	anoitecer calor cidade entardecer pôr do sol pôr do sol sobre prédios prédio
🌈	arco-íris	arco-íris chuva clima gay lésbica lgbt lgbtqia+ natureza orgulho queer transgênero
🌉	ponte à noite	noite ponte ponte à noite pontilhão
🌊	onda	água mar oceano onda praia surfe tsunami
🌋	vulcão	erupção vulcânica lava natureza vulcão
🌌	via láctea	céu espaço estrelado via láctea
🌍	globo mostrando Europa e África	África Europa globo mostrando Europa e África Terra
🌎	globo mostrando as Américas	América as Américas globo mostrando as Américas Terra
🌏	globo mostrando Ásia e Oceania	Ásia Austrália globo mostrando Ásia e Oceania Oceania planeta terra Terra
🌐	globo com meridianos	globo com meridianos meridianos
🌑	lua nova	escuro lua lua negra noite nova
🌒	lua crescente côncava	côncava crescente lua noite
🌓	quarto crescente	lua lua de quarto crescente quarto quarto crescente
🌔	lua crescente convexa	convexa crescente lua
🌕	lua cheia	cheia lua luar
🌖	lua minguante convexa	convexa lua minguante
🌗	quarto minguante	lua lua de quarto minguante quarto quarto minguante
🌘	lua minguante côncava	côncava lua minguante
🌙	lua crescente	crescente lua
🌚	rosto da lua nova	lua lua nova lua nova com rosto rosto rosto da lua nova
🌛	rosto da lua de quarto crescente	crescente lua noite quarto rosto
🌜	rosto da lua de quarto minguante	lua lua com rosto lua de quarto minguante quarto minguante quarto minguante com rosto rosto rosto da lua de quarto minguante
🌝	rosto da lua cheia	cheia lua lua cheia com rosto lua com rosto rosto rosto da lua cheia
🌞	rosto do sol	praia rosto sol
🌟	estrela brilhante	brilhante brilho cintilante estrela luminosa reluzente
🌠	estrela cadente	cadente cai estrela
🌡	termômetro	clima temperatura tempo termômetro
🌤	sol com nuvens	clima ensolarado nublado nuvem sol
🌥	nublado	clima nublado nuvem sol
🌦	sol com chuva	chuva clima nuvem sol sol com chuva
🌧	nuvem com chuva	chovendo chuva clima nuvem
🌨	nuvem com neve	clima frio neve nuvem
🌩	nuvem com relâmpago	clima nuvem nuvem com trovão relâmpago
🌪	tornado	clima furacão nuvem tornado
🌫	nevoeiro	clima furacão neblina nevoeiro nuvem
🌬	rosto de vento	clima nuvem rosto soprar sopro vento
🌭	cachorro-quente	cachorro quente cachorro-quente hot dog pão com salsicha pão com vina vina
🌮	taco	comida mexicana mexicano taco tacos
🌯	burrito	burrito comida mexicana mexicano
🌰	castanha	castanha planta
🌱	muda de planta	brotar broto jovem muda muda de planta planta jovem plantinha
🌲	conífera	árvore árvore de pinheiro conífera floresta natal pinheirinho pinheiro
🌳	árvore caidiça	árvore árvore cheia caidiça desfolha natureza
🌴	palmeira	árvore árvore de palmeira coqueiro palmeira
🌵	cacto	cacto deserto natureza planta seca
🌶	pimenta	apimentada apimentado pimenta tempero
🌷	tulipa	flor tulipa
🌸	flor de cerejeira	cereja cerejeira flor flor de cerejeira planta primavera
🌹	rosa	flor rosa
🌺	hibisco	flor hibisco planta primavera
🌻	girassol	flor girassol planta
🌼	flor	flor florescer planta
🌽	milho	comida espiga espiga de milho fome milho
🌾	planta de arroz	arroz comida espiga espiga de arroz fazenda grãos planta planta de arroz planta do arroz
🌿	erva	erva folha planta
🍀	trevo de quatro folhas	folhas irlandês planta quatro sorte sortudo trevo trevo de quatro folhas
🍁	folha de bordo	folha folha caída folha de bordo folha vermelha maple outono
🍂	folhas caídas	caídas cair folha folhas outono
🍃	folha ao vento	folha folha ao vento soprando vento
🍄	cogumelo	champignon cogumelo fungo mario planta
🍄‍🟫	cogumelo marrom	champignon cogumelo cogumelo marrom comida fungo fungos natureza trufa vegetal vegetariano
🍅	tomate	fruta fruto legume tomate vegetal
🍆	berinjela	beringela berinjela comida legume vegetal
🍇	uvas	fruta uva uvas
🍈	melão	fruta melão
🍉	melancia	fruta melancia
🍊	tangerina	cítrica fruta laranja tangerina
🍋	limão	azedo cítrico fruta lima limão limão siciliano
🍋‍🟩	lima	acidez caipirinha cítrica cítrico drink fruta lima limão limonada tequila tropical verde
🍌	banana	banana fruta
🍍	abacaxi	abacaxi comida fome fruta
🍎	maçã vermelha	fruta maçã vermelha
🍏	maçã verde	comida fome fruta maçã verde
🍐	pera	comida fome fruta pera
🍑	pêssego	fruta pêssego
🍒	cereja	cereja comida fome fruta frutas vermelhas
🍓	morango	comida fome fruta frutas vermelhas morango
🍔	hambúrguer	búrguer cheese burguer hambúrguer restaurante
🍕	pizza	fatia pizza restaurante
🍖	carne	carne carne com osso carne no osso churras churrasco osso restaurante
🍗	coxa de frango	aves comida coxa coxa de frango coxinha fome osso peru restaurante
🍘	biscoito de arroz	arroz biscoito de arroz bolacha de arroz cracker
🍙	arroz japonês	arroz bolinho de arroz comida fome japonês onigiri restaurante
🍚	arroz cozido	arroz arroz cozido comida fome restaurante
🍛	arroz com curry	arroz arroz com curry curry curry e arroz restaurante
🍜	lámen	comida fome lámen macarrão miojo quentinha ramen restaurante sopa tigela tigela de macarrão
🍝	espaguete	comida espaguete fome italiano macarrão macarronada restaurante
🍞	pão	pão pão de forma pão para fatiar restaurante torrada tostex
🍟	batata frita	batata frita comida fast food fome fritas lanchonete restaurante
🍠	batata assada	assada batata batata-doce doce restaurante
🍡	dango	bolinho de mochi bolinho de mochi no espetinho bolinho japonês comida dango doce fome japonês mochi mochiko sobremesa
🍢	oden	espetinho frutos do mar frutos do mar no espetinho oden restaurante
🍣	sushi	comida japonesa restaurante restaurante japonês sashimi sushi
🍤	camarão frito	camarão camarão empanado camarão frito restaurante tempura
🍥	bolinho de peixe	bolinho de peixe croquete peixe redemoinho restaurante
🍦	sorvete italiano	doce fome sobremesa sorvete sorvete de casquinha sorvete de massa sorvete italiano sorvete na casquinha
🍧	raspadinha de gelo	gelo raspadinha raspadinha de gelo restaurante sobremesa
🍨	sorvete	creme gelo restaurante sobremesa sorvete
🍩	donut	comida donut fome restaurante rosquinha sonho doce
🍪	biscoito	biscoito bolacha comida cookie doce fome sobremesa
🍫	chocolate	barra barra de chocolate chocolate doce fome
🍬	bala	bala balinha doce
🍭	pirulito	bala doce pirulito
🍮	pudim	pudim pudim de leite pudim de ovos restaurante
🍯	pote de mel	mel pote pote de mel restaurante
🍰	pão de ló de morango	bolo bolo recheado doce fatia fatia de bolo pão de ló pão de ló de morango restaurante sobremesa
🍱	bentô	almoço japonês bentô caixa caixa de bentô restaurante
🍲	panela	ensopado panela restaurante tigela de comida
🍳	ovo frito	comida culinária frigideira ovo ovo estrelado ovo frito restaurante
🍴	garfo e faca	almoço comer comida faca fome garfo garfo e faca jantar restaurante talher talheres
🍵	xícara de chá sem alça	bebida chá chá verde xícara xícara de chá xícara de chá sem alça
🍶	saquê	bar bebida copo garrafa garrafa e copo de saquê japonês restaurante saquê
🍷	vinho	bar bebida cálice de vinho restaurante taça vinho
🍸	coquetel	bar beber bebida cachaça coquetel happy hour martini restaurante taça taça de coquetel
🍹	bebida tropical	bar bebida coquetel coquetel de frutas drink happy hour restaurante tropical
🍺	cerveja	bar bebida caneca caneca de cerveja cerveja chopp gelada happy hour restaurante
🍻	canecas de cerveja	bar caneca cerveja chope Chopp restaurante
🍼	mamadeira	bebê leite leitinho mamadeira mamar neném
🍽	prato com talheres	almoço faca fome garfo jantar prato prato com talheres ao lado restaurante talheres
🍾	garrafa de champanhe	aniversário bar champagne champanha champanhe cidra comemorar espumante estourar festa garrafa parabéns
🍿	pipoca	balde cinema pipoca
🎀	laço de fita	comemoração fita laço presente
🎁	presente	comemoração embrulhado mimo presente
🎂	bolo de aniversário	aniversário bolo bolo de aniversário comemoração doce feliz aniversário festa niver
🎃	abóbora de halloween	abóbora comemoração dia das bruxas halloween jack lanterna
🎄	árvore de natal	árvore comemoração Natal pinheirinho
🎅	Papai Noel	comemoração festas natal noel papai
🎅🏻	Papai Noel: pele clara	comemoração festas natal noel papai pele clara
🎅🏼	Papai Noel: pele morena clara	comemoração festas natal noel papai pele morena clara
🎅🏽	Papai Noel: pele morena	comemoração festas natal noel papai pele morena
🎅🏾	Papai Noel: pele morena escura	comemoração festas natal noel papai pele morena escura
🎅🏿	Papai Noel: pele escura	comemoração festas natal noel papai pele escura
🎆	fogos de artifício	ano novo comemoração fogos fogos de artifício
🎇	vela estrela	comemoração fogo de artifício fogo de artifício vela estrela vela estrela
🎈	balão	aniversário balão celebração comemoração festa parabéns
🎉	cone de festa	alegria aniversário celebrar comemoração cone eba festa oba parabéns
🎊	confete	bola celebração comemoração confete eba oba parabéns
🎋	árvore de tanabata	árvore comemoração Estrelas Festival japonesa papel tanabata tiras
🎌	bandeiras cruzadas	bandeira comemoração cruzadas cruzar Japão Japonês
🎍	decoração de pinhos	bambu comemoração decoração de pinhas decoração de pinhos japonês pinha
🎎	bonecas japonesas	bonecas comemoração festival japanesas japonês
🎏	bandeira de carpas	bandeira carpas comemoração koinobori
🎐	carrilhão de vento	carrilhão de vento sino som vento
🎑	contemplação da lua	cerimônia de contemplação da lua comemoração contemplação contemplação da lua lua
🎒	mochila	bolsa escola mochila viagem viajar
🎓	chapéu de formatura	capelo chapéu comemoração formatura
🎖	medalha militar	condecoração medalha militar prêmio
🎗	fita de lembrete	celebração comemoração fita de lembrete laço lembrete
🎙	microfone de estúdio	estúdio microfone microfone de estúdio música
🎚	controle de volume	controle controle de volume música volume
🎛	botões giratórios	botões botões giratórios controle música
🎞	rolo de filmes	cinema filme rolo de filmes
🎟	ingresso de cinema	cinema entrada ingresso ticket
🎠	carrossel	carrossel cavalo cavalo de carrossel entretenimento parque de diversão
🎡	roda gigante	entretenimento gigante parque de diversões roda
🎢	montanha russa	entretenimento montanha parque de diversões parque temático russa
🎣	pesca	entretenimento peixe pesca pescador pescaria recreação vara
🎤	microfone	cantar entretenimento karaokê mic microfone música
🎥	câmera de cinema	câmera cinema entretenimento filmar filme hollywood
🎦	cinema	cinema entretenimento filme símbolo do cinema
🎧	fones de ouvido	entretenimento fone música ouvido som
🎨	paleta de tintas	arte artista artística museu paleta pintor pintura tinta
🎩	cartola	cartola chapéu chique entretenimento roupa
🎪	circo	circo entretenimento lona lona de circo tenda
🎫	ingresso	entretenimento ingresso
🎬	claquete	cena claquete entretenimento filme tomada
🎭	máscara	arte ator atriz drama dramática entretenimento espetáculo máscara peça performance teatro
🎮	videogame	controle game jogo jogos playstation video videogame xbox
🎯	no alvo	alvo certeiro dardos jogo mira mosca tiro
🎰	caça-níquel	aposta azar caça-níquel cassino jogo máquina
🎱	bilhar	bilhar bola oito jogo
🎲	jogo de dado	dado dados jogo sorte
🎳	boliche	bola boliche jogo strike
🎴	carta de flores	baralho carta de baralho carta de flores flores Hanafuda jogo de baralho
🎵	nota musical	música nota nota musical
🎶	notas musicais	música nota notas notas musicais
🎷	saxofone	instrumento instrumento musical música sax saxofone
🎸	guitarra	guitarra instrumento instrumento musical música
🎹	teclado musical	instrumento instrumento musical música piano teclado teclado musical
🎺	trompete	instrumento instrumento musical música trompete
🎻	violino	instrumento instrumento musical música violino
🎼	partitura musical	música partitura partitura musical
🎽	camiseta de corrida	camiseta corrida esporte faixa
🎾	tênis	bola esporte raquete tênis
🎿	esqui	bota esporte esqui esquiar neve
🏀	bola de basquete	basquete bola cesta esporte jogo
🏁	bandeira quadriculada	bandeira chegada corrida esporte quadriculada vitória
🏂	praticante de snowboard	esporte inverno neve ski snowboard
🏂🏻	praticante de snowboard: pele clara	esporte inverno neve pele clara ski snowboard
🏂🏼	praticante de snowboard: pele morena clara	esporte inverno neve pele morena clara ski snowboard
🏂🏽	praticante de snowboard: pele morena	esporte inverno neve pele morena ski snowboard
🏂🏾	praticante de snowboard: pele morena escura	esporte inverno neve pele morena escura ski snowboard
🏂🏿	praticante de snowboard: pele escura	esporte inverno neve pele escura ski snowboard
🏃	pessoa correndo	correndo correr corrida esporte maratona maratonista pessoa pressa
🏃‍♀	mulher correndo	corredora correndo corrida esporte garota guria maratona menina mulher pressa rápida rápido
🏃‍♀‍➡	mulher correndo: de frente para a direita	a corredora correndo corrida de direita esporte frente garota guria maratona menina mulher para pressa rápida rápido
🏃‍♂	homem correndo	corrida esporte homem homem correndo maratona
🏃‍♂‍➡	homem correndo: de frente para a direita	a corrida de direita esporte frente homem homem correndo maratona para
🏃‍➡	pessoa correndo: de frente para a direita	a correndo correr corrida de direita esporte frente maratona maratonista para pessoa pressa
🏃🏻	pessoa correndo: pele clara	correndo correr corrida esporte maratona maratonista pele clara pessoa pressa
🏃🏻‍♀	mulher correndo: pele clara	corredora correndo corrida esporte garota guria maratona menina mulher pele clara pressa rápida rápido
🏃🏻‍♀‍➡	mulher correndo: pele clara e de frente para a direita	a corredora correndo corrida de direita esporte frente garota guria maratona menina mulher para pele clara pressa rápida rápido
🏃🏻‍♂	homem correndo: pele clara	corrida esporte homem homem correndo maratona pele clara
🏃🏻‍♂‍➡	homem correndo: pele clara e de frente para a direita	a corrida de direita esporte frente homem homem correndo maratona para pele clara
🏃🏻‍➡	pessoa correndo: pele clara e de frente para a direita	a correndo correr corrida de direita esporte frente maratona maratonista para pele clara pessoa pressa
🏃🏼	pessoa correndo: pele morena clara	correndo correr corrida esporte maratona maratonista pele morena clara pessoa pressa
🏃🏼‍♀	mulher correndo: pele morena clara	corredora correndo corrida esporte garota guria maratona menina mulher pele morena clara pressa rápida rápido
🏃🏼‍♀‍➡	mulher correndo: pele morena clara e de frente para a direita	a corredora correndo corrida de direita esporte frente garota guria maratona menina mulher para pele morena clara pressa rápida rápido
🏃🏼‍♂	homem correndo: pele morena clara	corrida esporte homem homem correndo maratona pele morena clara
🏃🏼‍♂‍➡	homem correndo: pele morena clara e de frente para a direita	a corrida de direita esporte frente homem homem correndo maratona para pele morena clara
🏃🏼‍➡	pessoa correndo: pele morena clara e de frente para a direita	a correndo correr corrida de direita esporte frente maratona maratonista para pele morena clara pessoa pressa
🏃🏽	pessoa correndo: pele morena	correndo correr corrida esporte maratona maratonista pele morena pessoa pressa
🏃🏽‍♀	mulher correndo: pele morena	corredora correndo corrida esporte garota guria maratona menina mulher pele morena pressa rápida rápido
🏃🏽‍♀‍➡	mulher correndo: pele morena e de frente para a direita	a corredora correndo corrida de direita esporte frente garota guria maratona menina mulher para pele morena pressa rápida rápido
🏃🏽‍♂	homem correndo: pele morena	corrida esporte homem homem correndo maratona pele morena
🏃🏽‍♂‍➡	homem correndo: pele morena e de frente para a direita	a corrida de direita esporte frente homem homem correndo maratona para pele morena
🏃🏽‍➡	pessoa correndo: pele morena e de frente para a direita	a correndo correr corrida de direita esporte frente maratona maratonista para pele morena pessoa pressa
🏃🏾	pessoa correndo: pele morena escura	correndo correr corrida esporte maratona maratonista pele morena escura pessoa pressa
🏃🏾‍♀	mulher correndo: pele morena escura	corredora correndo corrida esporte garota guria maratona menina mulher pele morena escura pressa rápida rápido
🏃🏾‍♀‍➡	mulher correndo: pele morena escura e de frente para a direita	a corredora correndo corrida de direita esporte frente garota guria maratona menina mulher para pele morena escura pressa rápida rápido
🏃🏾‍♂	homem correndo: pele morena escura	corrida esporte homem homem correndo maratona pele morena escura
🏃🏾‍♂‍➡	homem correndo: pele morena escura e de frente para a direita	a corrida de direita esporte frente homem homem correndo maratona para pele morena escura
🏃🏾‍➡	pessoa correndo: pele morena escura e de frente para a direita	a correndo correr corrida de direita esporte frente maratona maratonista para pele morena escura pessoa pressa
🏃🏿	pessoa correndo: pele escura	correndo correr corrida esporte maratona maratonista pele escura pessoa pressa
🏃🏿‍♀	mulher correndo: pele escura	corredora correndo corrida esporte garota guria maratona menina mulher pele escura pressa rápida rápido
🏃🏿‍♀‍➡	mulher correndo: pele escura e de frente para a direita	a corredora correndo corrida de direita esporte frente garota guria maratona menina mulher para pele escura pressa rápida rápido
🏃🏿‍♂	homem correndo: pele escura	corrida esporte homem homem correndo maratona pele escura
🏃🏿‍♂‍➡	homem correndo: pele escura e de frente para a direita	a corrida de direita esporte frente homem homem correndo maratona para pele escura
🏃🏿‍➡	pessoa correndo: pele escura e de frente para a direita	a correndo correr corrida de direita esporte frente maratona maratonista para pele escura pessoa pressa
🏄	surfista	esporte onda ondas pessoa praia prancha surf surfista
🏄‍♀	mulher surfista	esporte garota guria mar menina mulher onda praia surfando surfe surfista
🏄‍♂	homem surfista	homem homem surfista surfando
🏄🏻	surfista: pele clara	esporte onda ondas pele clara pessoa praia prancha surf surfista
🏄🏻‍♀	mulher surfista: pele clara	esporte garota guria mar menina mulher onda pele clara praia surfando surfe surfista
🏄🏻‍♂	homem surfista: pele clara	homem homem surfista pele clara surfando
🏄🏼	surfista: pele morena clara	esporte onda ondas pele morena clara pessoa praia prancha surf surfista
🏄🏼‍♀	mulher surfista: pele morena clara	esporte garota guria mar menina mulher onda pele morena clara praia surfando surfe surfista
🏄🏼‍♂	homem surfista: pele morena clara	homem homem surfista pele morena clara surfando
🏄🏽	surfista: pele morena	esporte onda ondas pele morena pessoa praia prancha surf surfista
🏄🏽‍♀	mulher surfista: pele morena	esporte garota guria mar menina mulher onda pele morena praia surfando surfe surfista
🏄🏽‍♂	homem surfista: pele morena	homem homem surfista pele morena surfando
🏄🏾	surfista: pele morena escura	esporte onda ondas pele morena escura pessoa praia prancha surf surfista
🏄🏾‍♀	mulher surfista: pele morena escura	esporte garota guria mar menina mulher onda pele morena escura praia surfando surfe surfista
🏄🏾‍♂	homem surfista: pele morena escura	homem homem surfista pele morena escura surfando
🏄🏿	surfista: pele escura	esporte onda ondas pele escura pessoa praia prancha surf surfista
🏄🏿‍♀	mulher surfista: pele escura	esporte garota guria mar menina mulher onda pele escura praia surfando surfe surfista
🏄🏿‍♂	homem surfista: pele escura	homem homem surfista pele escura surfando
🏅	medalha esportiva	medalha medalha esportiva vitória
🏆	troféu	campeã campeão prêmio troféu
🏇	corrida de cavalos	cavalo corrida esporte jockey jóquei
🏇🏻	corrida de cavalos: pele clara	cavalo corrida esporte jockey jóquei pele clara
🏇🏼	corrida de cavalos: pele morena clara	cavalo corrida esporte jockey jóquei pele morena clara
🏇🏽	corrida de cavalos: pele morena	cavalo corrida esporte jockey jóquei pele morena
🏇🏾	corrida de cavalos: pele morena escura	cavalo corrida esporte jockey jóquei pele morena escura
🏇🏿	corrida de cavalos: pele escura	cavalo corrida esporte jockey jóquei pele escura
🏈	bola de futebol americano	americano bola esporte futebol super bowl
🏉	bola de rugby	americano bola esporte futebol rugby
🏊	pessoa nadando	esporte nadar natação olimpíada triatlo
🏊‍♀	mulher nadando	esporte homem nadadora nado natação olimpíada triatlo
🏊‍♂	homem nadando	homem homem nadando nadar natação
🏊🏻	pessoa nadando: pele clara	esporte nadar natação olimpíada pele clara triatlo
🏊🏻‍♀	mulher nadando: pele clara	esporte homem nadadora nado natação olimpíada pele clara triatlo
🏊🏻‍♂	homem nadando: pele clara	homem homem nadando nadar natação pele clara
🏊🏼	pessoa nadando: pele morena clara	esporte nadar natação olimpíada pele morena clara triatlo
🏊🏼‍♀	mulher nadando: pele morena clara	esporte homem nadadora nado natação olimpíada pele morena clara triatlo
🏊🏼‍♂	homem nadando: pele morena clara	homem homem nadando nadar natação pele morena clara
🏊🏽	pessoa nadando: pele morena	esporte nadar natação olimpíada pele morena triatlo
🏊🏽‍♀	mulher nadando: pele morena	esporte homem nadadora nado natação olimpíada pele morena triatlo
🏊🏽‍♂	homem nadando: pele morena	homem homem nadando nadar natação pele morena
🏊🏾	pessoa nadando: pele morena escura	esporte nadar natação olimpíada pele morena escura triatlo
🏊🏾‍♀	mulher nadando: pele morena escura	esporte homem nadadora nado natação olimpíada pele morena escura triatlo
🏊🏾‍♂	homem nadando: pele morena escura	homem homem nadando nadar natação pele morena escura
🏊🏿	pessoa nadando: pele escura	esporte nadar natação olimpíada pele escura triatlo
🏊🏿‍♀	mulher nadando: pele escura	esporte homem nadadora nado natação olimpíada pele escura triatlo
🏊🏿‍♂	homem nadando: pele escura	homem homem nadando nadar natação pele escura
🏋	pessoa levantando peso	bodybuilder esporte fisiculturista força levantar peso
🏋‍♀	mulher levantando peso	esporte força garota guria levantadora de peso levantar malhar menina mulher peso
🏋‍♂	homem levantando peso	esporte força homem homem levantando peso peso
🏋🏻	pessoa levantando peso: pele clara	bodybuilder esporte fisiculturista força levantar pele clara peso
🏋🏻‍♀	mulher levantando peso: pele clara	esporte força garota guria levantadora de peso levantar malhar menina mulher pele clara peso
🏋🏻‍♂	homem levantando peso: pele clara	esporte força homem homem levantando peso pele clara peso
🏋🏼	pessoa levantando peso: pele morena clara	bodybuilder esporte fisiculturista força levantar pele morena clara peso
🏋🏼‍♀	mulher levantando peso: pele morena clara	esporte força garota guria levantadora de peso levantar malhar menina mulher pele morena clara peso
🏋🏼‍♂	homem levantando peso: pele morena clara	esporte força homem homem levantando peso pele morena clara peso
🏋🏽	pessoa levantando peso: pele morena	bodybuilder esporte fisiculturista força levantar pele morena peso
🏋🏽‍♀	mulher levantando peso: pele morena	esporte força garota guria levantadora de peso levantar malhar menina mulher pele morena peso
🏋🏽‍♂	homem levantando peso: pele morena	esporte força homem homem levantando peso pele morena peso
🏋🏾	pessoa levantando peso: pele morena escura	bodybuilder esporte fisiculturista força levantar pele morena escura peso
🏋🏾‍♀	mulher levantando peso: pele morena escura	esporte força garota guria levantadora de peso levantar malhar menina mulher pele morena escura peso
🏋🏾‍♂	homem levantando peso: pele morena escura	esporte força homem homem levantando peso pele morena escura peso
🏋🏿	pessoa levantando peso: pele escura	bodybuilder esporte fisiculturista força levantar pele escura peso
🏋🏿‍♀	mulher levantando peso: pele escura	esporte força garota guria levantadora de peso levantar malhar menina mulher pele escura peso
🏋🏿‍♂	homem levantando peso: pele escura	esporte força homem homem levantando peso pele escura peso
🏌	golfista	bola esporte golf golfe golfista jogando
🏌‍♀	mulher golfista	bola esporte garota golf golfe golfista menina mulher
🏌‍♂	homem golfista	golfe homem homem golfista homem jogando golfe
🏌🏻	golfista: pele clara	bola esporte golf golfe golfista jogando pele clara
🏌🏻‍♀	mulher golfista: pele clara	bola esporte garota golf golfe golfista menina mulher pele clara
🏌🏻‍♂	homem golfista: pele clara	golfe homem homem golfista homem jogando golfe pele clara
🏌🏼	golfista: pele morena clara	bola esporte golf golfe golfista jogando pele morena clara
🏌🏼‍♀	mulher golfista: pele morena clara	bola esporte garota golf golfe golfista menina mulher pele morena clara
🏌🏼‍♂	homem golfista: pele morena clara	golfe homem homem golfista homem jogando golfe pele morena clara
🏌🏽	golfista: pele morena	bola esporte golf golfe golfista jogando pele morena
🏌🏽‍♀	mulher golfista: pele morena	bola esporte garota golf golfe golfista menina mulher pele morena
🏌🏽‍♂	homem golfista: pele morena	golfe homem homem golfista homem jogando golfe pele morena
🏌🏾	golfista: pele morena escura	bola esporte golf golfe golfista jogando pele morena escura
🏌🏾‍♀	mulher golfista: pele morena escura	bola esporte garota golf golfe golfista menina mulher pele morena escura
🏌🏾‍♂	homem golfista: pele morena escura	golfe homem homem golfista homem jogando golfe pele morena escura
🏌🏿	golfista: pele escura	bola esporte golf golfe golfista jogando pele escura
🏌🏿‍♀	mulher golfista: pele escura	bola esporte garota golf golfe golfista menina mulher pele escura
🏌🏿‍♂	homem golfista: pele escura	golfe homem homem golfista homem jogando golfe pele escura
🏍	motocicleta	corrida moto motocicleta veículo
🏎	carro de corrida	automobilismo carro carro de corrida corrida
🏏	críquete	betes bola críquete jogo taco
🏐	bola de vôlei	bola jogar jogo vôlei
🏑	hóquei de campo	bola campo hóquei hóquei de campo jogo taco
🏒	hóquei no gelo	disco gelo hóquei hóquei no gelo jogo taco
🏓	pingue-pongue	mesa pingpong pingue-pongue raquete tênis
🏔	montanha com neve	alpes frio montanha montanha com neve neve
🏕	acampamento	acampamento barraca
🏖	praia e guarda-sol	guarda-sol praia praia e guarda-sol
🏗	construção	construção guindaste obra
🏘	casas	casas
🏙	cidade	cidade prédios urbano
🏚	casa abandonada	casa casa abandonada
🏛	prédio grego	arquitetura clássico grego prédio grego
🏜	deserto	clima seco deserto
🏝	ilha deserta	ilha ilha deserta palmeira praia
🏞	parque nacional	parque parque com rio parque nacional reserva florestal rio
🏟	estádio	arena estádio
🏠	casa	casa construção domicílio lar residência
🏡	casa com jardim	casa casa com jardim construção jardim lar
🏢	edifício comercial	edifício edifício comercial escritório
🏣	correio japonês	correio japonês oriental prédio
🏤	correio	correio europeu prédio
🏥	hospital	doente hospital internado médico prédio
🏦	banco	banco prédio
🏧	símbolo de caixa automático	ATM automático banco caixa dinheiro eletrônico grana saque símbolo
🏨	hotel	hotel prédio
🏩	motel	amor hotel motel prédio
🏪	loja de conveniência	24 horas 24h conveniência loja loja de conveniência prédio
🏫	escola	colégio escola prédio prédio da escola
🏬	loja de departamentos	departamentos estabelecimento comercial loja loja de departamentos
🏭	fábrica	fábrica prédio
🏮	lanterna vermelha de papel	bar izakaya lanterna papel restaurante vermelha
🏯	castelo japonês	castelo japonês pagoda pagode prédio
🏰	castelo	castelo castelo europeu castelo medieval prédio
🏳	bandeira branca	bandeira branca paz tremulando
🏳‍⚧	bandeira transgênero	azul claro bandeira branco rosa transgênero
🏳‍🌈	bandeira do arco-íris	arco-íris bandeira bissexual gay lésbica lgbt lgbtq lgbtqia orgulho transexual transgênero travesti
🏴	bandeira preta	bandeira preta tremulando
🏴‍☠	bandeira de pirata	bandeira caveira osso pirata saque tesouro
🏴󠁧󠁢󠁥󠁮󠁧󠁿	bandeira: Inglaterra	bandeira
🏴󠁧󠁢󠁳󠁣󠁴󠁿	bandeira: Escócia	bandeira
🏴󠁧󠁢󠁷󠁬󠁳󠁿	bandeira: País de Gales	bandeira
🏵	roseta	flor flor amarela planta primavera roseta
🏷	etiqueta	etiqueta identificar rótulo
🏸	badminton	badminton jogo peteca raquete
🏹	arco e flecha	arco arco e flecha arma flecha sagitário zodíaco
🏺	ânfora	ânfora ornamento chinês vaso vaso chinês
🏻	pele clara	pele pele clara tipo 1–2 tom
🏼	pele morena clara	clara morena pele tipo 3 tom
🏽	pele morena	pele pele morena tipo 4 tom
🏾	pele morena escura	escura morena pele tipo 5 tom
🏿	pele escura	pele escura tipo 6 tom de pele
🐀	rato	animal ratazana rato
🐁	camundongo	animal camundongo ratinho
🐂	boi	animal boi Touro zodíaco
🐃	búfalo-asiático	água animal búfalo búfalo-asiático
🐄	vaca	animal fazenda vaca
🐅	tigre	animal tigre
🐆	leopardo	animal leopardo onça
🐇	coelho	animal coelhinho coelhinho da páscoa coelho
🐈	gato	animal felino gato
🐈‍⬛	gato preto	animal azar dia das bruxas felino gata gato halloween miado miau preto
🐉	dragão	animal dragão game of thrones
🐊	crocodilo	animal crocodilo jacaré
🐋	baleia	animal baleia mar oceano
🐌	caracol	animal caracol escargot
🐍	cobra	animal cobra réptil serpente
🐎	cavalo	animal cavalo corrida equestre
🐏	carneiro	animal áries carneiro chifre zodíaco
🐐	cabra	animal bode cabra capricórnio zodíaco
🐑	ovelha	animal fazenda lã ovelha
🐒	macaco	animal macaco
🐓	galo	animal ave galo
🐔	galinha	animal ave galinha
🐕	cachorro	animal cachorro cão
🐕‍🦺	cão de serviço	accessibilidade assistência cachorro cadela cão cão de serviço cão-guia pastor alemão serviço
🐖	porco	animal porco
🐗	javali	animal javali
🐘	elefante	animal elefante
🐙	polvo	animal oceano octopus polvo
🐚	caramujo	animal caramujo concha concha do mar concha em espiral
🐛	inseto	animal centopeia inseto lagarta
🐜	formiga	animal formiga inseto
🐝	abelha	abelha animal inseto natureza
🐞	joaninha	animal besouro inseto joaninha tipo de besouro
🐟	peixe	animal peixe Peixes pesca pescar signo de peixes zodíaco
🐠	peixe tropical	animal peixe peixe tropical
🐡	baiacu	animal baiacu peixe
🐢	tartaruga	animal tartaruga
🐣	pintinho chocando	animal ave bebê chocando filhote galinha pintinho pinto
🐤	pintinho de perfil	animal ave bebê filhote galinha pintinho pintinho de perfil pinto rosto de pintinho
🐥	pintinho de frente	animal ave bebê fihote galinha pintinho pintinho de frente pintinho olhando para frente pinto
🐦	pássaro	animal pássaro
🐦‍⬛	pássaro preto	animal ave bico corvo gralha passarinho pássaro preto
🐦‍🔥	fênix	fantasia fênix imortal pássaro de fogo reemergir reencarnação reencarnar reincarnação renascer renascimento reviver transformação
🐧	pinguim	animal antartica frio pinguim
🐨	coala	animal coala
🐩	poodle	animal cachorro poodle
🐪	camelo	animal camelo camelo de uma só corcova corcova deserto dromedário
🐫	camelo com duas corcovas	animal camelo camelo asiático com duas corcovas camelo com duas corcovas corcova deserto
🐬	golfinho	animal golfinho oceano
🐭	rosto de camundongo	animal camundongo ratinho rato rosto rosto de camundongo
🐮	rosto de vaca	animal fazenda leite muuu rosto rosto de vaca vaca vaquinha
🐯	rosto de tigre	animal rosto de tigre tigre
🐰	rosto de coelho	animal coelho rosto rosto de coelho
🐱	rosto de gato	animal felino gatinho gato rosto rosto de gato
🐲	rosto de dragão	animal dragão rosto rosto de dragão
🐳	baleia esguichando água	animal baleia baleia esguichando água esguicho
🐴	rosto de cavalo	animal cavalo equino rosto rosto de cavalo
🐵	rosto de macaco	animal macaco rosto rosto de macaco
🐶	rosto de cachorro	animal cachorro rosto rosto de cachorro
🐷	rosto de porco	animal porco rosto rosto de porco
🐸	sapo	animal rosto rosto de sapo sapo
🐹	rosto de hamster	animal hamster rosto rosto de hamster
🐺	rosto de lobo	animal lobo rosto rosto de lobo
🐻	rosto de urso	animal rosto rosto de urso urso
🐻‍❄	urso polar	ártico branco urso urso polar
🐼	rosto de panda	animal panda rosto rosto de panda
🐽	nariz de porco	animal nariz nariz de porco porco rosto
🐾	patas	animal pata patas patinhas de cachorro pegada pegada de pata
🐿	esquilo	animal esquilo
👀	olhos	olhando olho olhos rosto tô de olho
👁	olho	olho parte do corpo rosto
👁‍🗨	olho no balão de diálogo	balão de diálogo olho olho no balão de diálogo testemunha
👂	orelha	corpo escutar orelha ouvido
👂🏻	orelha: pele clara	corpo escutar orelha ouvido pele clara
👂🏼	orelha: pele morena clara	corpo escutar orelha ouvido pele morena clara
👂🏽	orelha: pele morena	corpo escutar orelha ouvido pele morena
👂🏾	orelha: pele morena escura	corpo escutar orelha ouvido pele morena escura
👂🏿	orelha: pele escura	corpo escutar orelha ouvido pele escura
👃	nariz	cheirar cheiro corpo nariz odor rosto
👃🏻	nariz: pele clara	cheirar cheiro corpo nariz odor pele clara rosto
👃🏼	nariz: pele morena clara	cheirar cheiro corpo nariz odor pele morena clara rosto
👃🏽	nariz: pele morena	cheirar cheiro corpo nariz odor pele morena rosto
👃🏾	nariz: pele morena escura	cheirar cheiro corpo nariz odor pele morena escura rosto
👃🏿	nariz: pele escura	cheirar cheiro corpo nariz odor pele escura rosto
👄	boca	batom beijo boca corpo lábios rosto
👅	língua	corpo língua rosto
👆	dorso da mão com indicador apontando para cima	cima costas dedo dedo para cima dorso indicador mão
👆🏻	dorso da mão com indicador apontando para cima: pele clara	cima costas dedo dedo para cima dorso indicador mão pele clara
👆🏼	dorso da mão com indicador apontando para cima: pele morena clara	cima costas dedo dedo para cima dorso indicador mão pele morena clara
👆🏽	dorso da mão com indicador apontando para cima: pele morena	cima costas dedo dedo para cima dorso indicador mão pele morena
👆🏾	dorso da mão com indicador apontando para cima: pele morena escura	cima costas dedo dedo para cima dorso indicador mão pele morena escura
👆🏿	dorso da mão com indicador apontando para cima: pele escura	cima costas dedo dedo para cima dorso indicador mão pele escura
👇	dorso da mão com indicador apontando para baixo	abaixo costas da mão dedo dedo apontado para baixo dedo indicador dedo para baixo dorso da mão com dedo indicador apontando para baixo embaixo
👇🏻	dorso da mão com indicador apontando para baixo: pele clara	abaixo costas da mão dedo dedo apontado para baixo dedo indicador dedo para baixo dorso da mão com dedo indicador apontando para baixo embaixo pele clara
👇🏼	dorso da mão com indicador apontando para baixo: pele morena clara	abaixo costas da mão dedo dedo apontado para baixo dedo indicador dedo para baixo dorso da mão com dedo indicador apontando para baixo embaixo pele morena clara
👇🏽	dorso da mão com indicador apontando para baixo: pele morena	abaixo costas da mão dedo dedo apontado para baixo dedo indicador dedo para baixo dorso da mão com dedo indicador apontando para baixo embaixo pele morena
👇🏾	dorso da mão com indicador apontando para baixo: pele morena escura	abaixo costas da mão dedo dedo apontado para baixo dedo indicador dedo para baixo dorso da mão com dedo indicador apontando para baixo embaixo pele morena escura
👇🏿	dorso da mão com indicador apontando para baixo: pele escura	abaixo costas da mão dedo dedo apontado para baixo dedo indicador dedo para baixo dorso da mão com dedo indicador apontando para baixo embaixo pele escura
👈	dorso da mão com indicador apontando para a esquerda	costas dedo dorso esquerda indicador mão
👈🏻	dorso da mão com indicador apontando para a esquerda: pele clara	costas dedo dorso esquerda indicador mão pele clara
👈🏼	dorso da mão com indicador apontando para a esquerda: pele morena clara	costas dedo dorso esquerda indicador mão pele morena clara
👈🏽	dorso da mão com indicador apontando para a esquerda: pele morena	costas dedo dorso esquerda indicador mão pele morena
👈🏾	dorso da mão com indicador apontando para a esquerda: pele morena escura	costas dedo dorso esquerda indicador mão pele morena escura
👈🏿	dorso da mão com indicador apontando para a esquerda: pele escura	costas dedo dorso esquerda indicador mão pele escura
👉	dorso da mão com indicador apontando para a direita	apontar costas dedo direita dorso indicador mão
👉🏻	dorso da mão com indicador apontando para a direita: pele clara	apontar costas dedo direita dorso indicador mão pele clara
👉🏼	dorso da mão com indicador apontando para a direita: pele morena clara	apontar costas dedo direita dorso indicador mão pele morena clara
👉🏽	dorso da mão com indicador apontando para a direita: pele morena	apontar costas dedo direita dorso indicador mão pele morena
👉🏾	dorso da mão com indicador apontando para a direita: pele morena escura	apontar costas dedo direita dorso indicador mão pele morena escura
👉🏿	dorso da mão com indicador apontando para a direita: pele escura	apontar costas dedo direita dorso indicador mão pele escura
👊	soco	beleza fechado força mão punho soco tá ligado
👊🏻	soco: pele clara	beleza fechado força mão pele clara punho soco tá ligado
👊🏼	soco: pele morena clara	beleza fechado força mão pele morena clara punho soco tá ligado
👊🏽	soco: pele morena	beleza fechado força mão pele morena punho soco tá ligado
👊🏾	soco: pele morena escura	beleza fechado força mão pele morena escura punho soco tá ligado
👊🏿	soco: pele escura	beleza fechado força mão pele escura punho soco tá ligado
👋	mão acenando	acenando aceno até mais está aí? flw mão oi olá taí? tchau
👋🏻	mão acenando: pele clara	acenando aceno até mais está aí? flw mão oi olá pele clara taí? tchau
👋🏼	mão acenando: pele morena clara	acenando aceno até mais está aí? flw mão oi olá pele morena clara taí? tchau
👋🏽	mão acenando: pele morena	acenando aceno até mais está aí? flw mão oi olá pele morena taí? tchau
👋🏾	mão acenando: pele morena escura	acenando aceno até mais está aí? flw mão oi olá pele morena escura taí? tchau
👋🏿	mão acenando: pele escura	acenando aceno até mais está aí? flw mão oi olá pele escura taí? tchau
👌	sinal de ok	beliscar certo concordo mão ok ótimo rude sinal sinalizando
👌🏻	sinal de ok: pele clara	beliscar certo concordo mão ok ótimo pele clara rude sinal sinalizando
👌🏼	sinal de ok: pele morena clara	beliscar certo concordo mão ok ótimo pele morena clara rude sinal sinalizando
👌🏽	sinal de ok: pele morena	beliscar certo concordo mão ok ótimo pele morena rude sinal sinalizando
👌🏾	sinal de ok: pele morena escura	beliscar certo concordo mão ok ótimo pele morena escura rude sinal sinalizando
👌🏿	sinal de ok: pele escura	beliscar certo concordo mão ok ótimo pele escura rude sinal sinalizando
👍	polegar para cima	beleza cima concordo dedão joia mão ok polegar sim sinal valeu
👍🏻	polegar para cima: pele clara	beleza cima concordo dedão joia mão ok pele clara polegar sim sinal valeu
👍🏼	polegar para cima: pele morena clara	beleza cima concordo dedão joia mão ok pele morena clara polegar sim sinal valeu
👍🏽	polegar para cima: pele morena	beleza cima concordo dedão joia mão ok pele morena polegar sim sinal valeu
👍🏾	polegar para cima: pele morena escura	beleza cima concordo dedão joia mão ok pele morena escura polegar sim sinal valeu
👍🏿	polegar para cima: pele escura	beleza cima concordo dedão joia mão ok pele escura polegar sim sinal valeu
👎	polegar para baixo	dedão dedão para baixo desaprovação desaprovado mão não não gostei para baixo polegar para baixo ruim sinal
👎🏻	polegar para baixo: pele clara	dedão dedão para baixo desaprovação desaprovado mão não não gostei para baixo pele clara polegar para baixo ruim sinal
👎🏼	polegar para baixo: pele morena clara	dedão dedão para baixo desaprovação desaprovado mão não não gostei para baixo pele morena clara polegar para baixo ruim sinal
👎🏽	polegar para baixo: pele morena	dedão dedão para baixo desaprovação desaprovado mão não não gostei para baixo pele morena polegar para baixo ruim sinal
👎🏾	polegar para baixo: pele morena escura	dedão dedão para baixo desaprovação desaprovado mão não não gostei para baixo pele morena escura polegar para baixo ruim sinal
👎🏿	polegar para baixo: pele escura	dedão dedão para baixo desaprovação desaprovado mão não não gostei para baixo pele escura polegar para baixo ruim sinal
👏	mãos aplaudindo	aplauso bom trabalho mãos mãos aplaudindo palmas parabéns sinal
👏🏻	mãos aplaudindo: pele clara	aplauso bom trabalho mãos mãos aplaudindo palmas parabéns pele clara sinal
👏🏼	mãos aplaudindo: pele morena clara	aplauso bom trabalho mãos mãos aplaudindo palmas parabéns pele morena clara sinal
👏🏽	mãos aplaudindo: pele morena	aplauso bom trabalho mãos mãos aplaudindo palmas parabéns pele morena sinal
👏🏾	mãos aplaudindo: pele morena escura	aplauso bom trabalho mãos mãos aplaudindo palmas parabéns pele morena escura sinal
👏🏿	mãos aplaudindo: pele escura	aplauso bom trabalho mãos mãos aplaudindo palmas parabéns pele escura sinal
👐	mãos abertas	abertas mão mãos abertas sinal sinal de mãos abertas
👐🏻	mãos abertas: pele clara	abertas mão mãos abertas pele clara sinal sinal de mãos abertas
👐🏼	mãos abertas: pele morena clara	abertas mão mãos abertas pele morena clara sinal sinal de mãos abertas
👐🏽	mãos abertas: pele morena	abertas mão mãos abertas pele morena sinal sinal de mãos abertas
👐🏾	mãos abertas: pele morena escura	abertas mão mãos abertas pele morena escura sinal sinal de mãos abertas
👐🏿	mãos abertas: pele escura	abertas mão mãos abertas pele escura sinal sinal de mãos abertas
👑	coroa	acessório coroa família real game of thrones medieval rainha realeza rei reinado
👒	chapéu feminino	acessório chapéu fashion feminino
👓	óculos	acessório óculos
👔	gravata	acessório gravata roupa
👕	camiseta	camisa camiseta roupa
👖	jeans	calça jeans roupa
👗	vestido	peça única roupa vestido
👘	quimono	quimono roupa vestir
👙	biquíni	banho biquíni piscina praia roupa
👚	roupas femininas	azul blusa camiseta feminina roupa
👛	bolsinha	acessório bolsa bolsinha moeda niqueleira porta rosa
👜	bolsa de mão	acessório bolsa fashion mala mão
👝	bolsa pequena	acessório bolsa carteira fashion pequena
👞	sapato masculino	acessório sapato masculino sapatos
👟	tênis de corrida	acessório correr corrida esportivo sapato tênis
👠	sapato de salto alto	acessório alto chique fashion moda mulher salto sapato scarpin
👡	sandália feminina	acessório feminino médio salto sandália
👢	bota feminina	acessório bota calçado feminina médio salto
👣	pegadas	corpo gravura pé pegadas pés descalços rastro
👤	silhueta de busto	busto mistério pessoas silhueta sombra
👥	silhueta de bustos	amigos busto dupla pessoas silhueta silhueta de bustos
👦	menino	garoto guri jovem loiro menino pessoas piá
👦🏻	menino: pele clara	garoto guri jovem loiro menino pele clara pessoas piá
👦🏼	menino: pele morena clara	garoto guri jovem loiro menino pele morena clara pessoas piá
👦🏽	menino: pele morena	garoto guri jovem loiro menino pele morena pessoas piá
👦🏾	menino: pele morena escura	garoto guri jovem loiro menino pele morena escura pessoas piá
👦🏿	menino: pele escura	garoto guri jovem loiro menino pele escura pessoas piá
👧	menina	filha garota menina menininha neta pessoas
👧🏻	menina: pele clara	filha garota menina menininha neta pele clara pessoas
👧🏼	menina: pele morena clara	filha garota menina menininha neta pele morena clara pessoas
👧🏽	menina: pele morena	filha garota menina menininha neta pele morena pessoas
👧🏾	menina: pele morena escura	filha garota menina menininha neta pele morena escura pessoas
👧🏿	menina: pele escura	filha garota menina menininha neta pele escura pessoas
👨	homem	adulto amigo homem irmão marido namorado
👨‍⚕	homem profissional da saúde	doutor enfermeiro homem homem profissional da saúde médico saúde terapeuta
👨‍⚖	juiz	balança homem juiz juíz justiça
👨‍✈	piloto de avião homem	avião homem piloto piloto de avião homem
👨‍❤‍👨	casal apaixonado: homem e homem	casal casal apaixonado casal com um coração coração homem pessoas romance
👨‍❤‍💋‍👨	beijo: homem e homem	amor beijar beijo casal coração homem pessoas romance
👨‍🌾	fazendeiro	agricultor fazendeiro homem jardineiro
👨‍🍳	cozinheiro	chef cozinheiro homem restaurante
👨‍🍼	homem alimentando bebê	alimentando amamentação amamentando amor bebê homem neném pai papai pessoa recém nascido recém-nascido
👨‍🎓	estudante	aluno colando grau estudante formando graduação homem
👨‍🎤	cantor homem	artista ator cantor homem pop rock
👨‍🎨	artista plástico	artista homem pintor pintura plástico quadros
👨‍🏫	professor	educador homem instrutor mestre professor
👨‍🏭	operário	fábrica homem indústria metalúrgico operário trabalhador
👨‍👦	família: homem e menino	família filho homem mãe menino pai pessoas um filho
👨‍👦‍👦	família: homem, menino e menino	família filho homem mãe menino pai pessoas um filho
👨‍👧	família: homem e menina	família filho homem mãe menina pai pessoas um filho
👨‍👧‍👦	família: homem, menina e menino	família filho homem mãe menina menino pai pessoas um filho
👨‍👧‍👧	família: homem, menina e menina	família filho homem mãe menina pai pessoas um filho
👨‍👨‍👦	família: homem, homem e menino	família filho homem mãe menino pai pessoas um filho
👨‍👨‍👦‍👦	família: homem, homem, menino e menino	família filho homem mãe menino pai pessoas um filho
👨‍👨‍👧	família: homem, homem e menina	família filho homem mãe menina pai pessoas um filho
👨‍👨‍👧‍👦	família: homem, homem, menina e menino	família filho homem mãe menina menino pai pessoas um filho
👨‍👨‍👧‍👧	família: homem, homem, menina e menina	família filho homem mãe menina pai pessoas um filho
👨‍👩‍👦	família: homem, mulher e menino	família filho homem mãe menino mulher pai pessoas um filho
👨‍👩‍👦‍👦	família: homem, mulher, menino e menino	família filho homem mãe menino mulher pai pessoas um filho
👨‍👩‍👧	família: homem, mulher e menina	família filho homem mãe menina mulher pai pessoas um filho
👨‍👩‍👧‍👦	família: homem, mulher, menina e menino	família filho homem mãe menina menino mulher pai pessoas um filho
👨‍👩‍👧‍👧	família: homem, mulher, menina e menina	família filho homem mãe menina mulher pai pessoas um filho
👨‍💻	tecnólogo	codificador computador criador desenvolvedor homem inventor programador software tecnólogo
👨‍💼	funcionário de escritório	arquiteto colarinho branco empresário escritório funcionário de escritório gerente homem
👨‍🔧	mecânico	eletricista encanador homem mecânico prestador de serviços
👨‍🔬	cientista homem	biólogo cientista homem físico homem professor químico
👨‍🚀	astronauta homem	astronauta homem espaço foguete homem
👨‍🚒	bombeiro homem	bombeiro caminhão corpo de bombeiros fogo homem incêndio
👨‍🦯	homem com bengala para cego	accessibilidade cego homem homem com bengala para cego
👨‍🦯‍➡	homem com bengala para cego: de frente para a direita	a accessibilidade cego de direita frente homem homem com bengala para cego para
👨‍🦰	homem: cabelo vermelho	adulto amigo cabelo vermelho homem irmão marido namorado
👨‍🦱	homem: cabelo cacheado	adulto amigo cabelo cacheado homem irmão marido namorado
👨‍🦲	homem: careca	adulto amigo careca homem irmão marido namorado
👨‍🦳	homem: cabelo branco	adulto amigo cabelo branco homem irmão marido namorado
👨‍🦼	homem em cadeira de rodas motorizada	acessibilidade cadeira de rodas homem homem em cadeira de rodas motorizada
👨‍🦼‍➡	homem em cadeira de rodas motorizada: de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas motorizada para
👨‍🦽	homem em cadeira de rodas manual	acessibilidade cadeira de rodas homem homem em cadeira de rodas manual
👨‍🦽‍➡	homem em cadeira de rodas manual: de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas manual para
👨🏻	homem: pele clara	adulto amigo homem irmão marido namorado pele clara
👨🏻‍⚕	homem profissional da saúde: pele clara	doutor enfermeiro homem homem profissional da saúde médico pele clara saúde terapeuta
👨🏻‍⚖	juiz: pele clara	balança homem juiz juíz justiça pele clara
👨🏻‍✈	piloto de avião homem: pele clara	avião homem pele clara piloto piloto de avião homem
👨🏻‍❤‍👨🏻	casal apaixonado: homem, homem e pele clara	casal casal apaixonado casal com um coração coração homem pele clara pessoas romance
👨🏻‍❤‍👨🏼	casal apaixonado: homem, homem, pele clara e pele morena clara	casal casal apaixonado casal com um coração coração homem pele clara pele morena clara pessoas romance
👨🏻‍❤‍👨🏽	casal apaixonado: homem, homem, pele clara e pele morena	casal casal apaixonado casal com um coração coração homem pele clara pele morena pessoas romance
👨🏻‍❤‍👨🏾	casal apaixonado: homem, homem, pele clara e pele morena escura	casal casal apaixonado casal com um coração coração homem pele clara pele morena escura pessoas romance
👨🏻‍❤‍👨🏿	casal apaixonado: homem, homem, pele clara e pele escura	casal casal apaixonado casal com um coração coração homem pele clara pele escura pessoas romance
👨🏻‍❤‍💋‍👨🏻	beijo: homem, homem e pele clara	amor beijar beijo casal coração homem pele clara pessoas romance
👨🏻‍❤‍💋‍👨🏼	beijo: homem, homem, pele clara e pele morena clara	amor beijar beijo casal coração homem pele clara pele morena clara pessoas romance
👨🏻‍❤‍💋‍👨🏽	beijo: homem, homem, pele clara e pele morena	amor beijar beijo casal coração homem pele clara pele morena pessoas romance
👨🏻‍❤‍💋‍👨🏾	beijo: homem, homem, pele clara e pele morena escura	amor beijar beijo casal coração homem pele clara pele morena escura pessoas romance
👨🏻‍❤‍💋‍👨🏿	beijo: homem, homem, pele clara e pele escura	amor beijar beijo casal coração homem pele clara pele escura pessoas romance
👨🏻‍🌾	fazendeiro: pele clara	agricultor fazendeiro homem jardineiro pele clara
👨🏻‍🍳	cozinheiro: pele clara	chef cozinheiro homem pele clara restaurante
👨🏻‍🍼	homem alimentando bebê: pele clara	alimentando amamentação amamentando amor bebê homem neném pai papai pele clara pessoa recém nascido recém-nascido
👨🏻‍🎓	estudante: pele clara	aluno colando grau estudante formando graduação homem pele clara
👨🏻‍🎤	cantor homem: pele clara	artista ator cantor homem pele clara pop rock
👨🏻‍🎨	artista plástico: pele clara	artista homem pele clara pintor pintura plástico quadros
👨🏻‍🏫	professor: pele clara	educador homem instrutor mestre pele clara professor
👨🏻‍🏭	operário: pele clara	fábrica homem indústria metalúrgico operário pele clara trabalhador
👨🏻‍🐰‍👨🏼	homens com orelhas de coelho: pele clara e pele morena clara	coelho dançarino festa homem meninos orelhas pele clara pele morena clara
👨🏻‍🐰‍👨🏽	homens com orelhas de coelho: pele clara e pele morena	coelho dançarino festa homem meninos orelhas pele clara pele morena
👨🏻‍🐰‍👨🏾	homens com orelhas de coelho: pele clara e pele morena escura	coelho dançarino festa homem meninos orelhas pele clara pele morena escura
👨🏻‍🐰‍👨🏿	homens com orelhas de coelho: pele clara e pele escura	coelho dançarino festa homem meninos orelhas pele clara pele escura
👨🏻‍💻	tecnólogo: pele clara	codificador computador criador desenvolvedor homem inventor pele clara programador software tecnólogo
👨🏻‍💼	funcionário de escritório: pele clara	arquiteto colarinho branco empresário escritório funcionário de escritório gerente homem pele clara
👨🏻‍🔧	mecânico: pele clara	eletricista encanador homem mecânico pele clara prestador de serviços
👨🏻‍🔬	cientista homem: pele clara	biólogo cientista homem físico homem pele clara professor químico
👨🏻‍🚀	astronauta homem: pele clara	astronauta homem espaço foguete homem pele clara
👨🏻‍🚒	bombeiro homem: pele clara	bombeiro caminhão corpo de bombeiros fogo homem incêndio pele clara
👨🏻‍🤝‍👨🏼	dois homens de mãos dadas: pele clara e pele morena clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele morena clara pessoas
👨🏻‍🤝‍👨🏽	dois homens de mãos dadas: pele clara e pele morena	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele morena pessoas
👨🏻‍🤝‍👨🏾	dois homens de mãos dadas: pele clara e pele morena escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele morena escura pessoas
👨🏻‍🤝‍👨🏿	dois homens de mãos dadas: pele clara e pele escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele escura pessoas
👨🏻‍🦯	homem com bengala para cego: pele clara	accessibilidade cego homem homem com bengala para cego pele clara
👨🏻‍🦯‍➡	homem com bengala para cego: pele clara e de frente para a direita	a accessibilidade cego de direita frente homem homem com bengala para cego para pele clara
👨🏻‍🦰	homem: pele clara e cabelo vermelho	adulto amigo cabelo vermelho homem irmão marido namorado pele clara
👨🏻‍🦱	homem: pele clara e cabelo cacheado	adulto amigo cabelo cacheado homem irmão marido namorado pele clara
👨🏻‍🦲	homem: pele clara e careca	adulto amigo careca homem irmão marido namorado pele clara
👨🏻‍🦳	homem: pele clara e cabelo branco	adulto amigo cabelo branco homem irmão marido namorado pele clara
👨🏻‍🦼	homem em cadeira de rodas motorizada: pele clara	acessibilidade cadeira de rodas homem homem em cadeira de rodas motorizada pele clara
👨🏻‍🦼‍➡	homem em cadeira de rodas motorizada: pele clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas motorizada para pele clara
👨🏻‍🦽	homem em cadeira de rodas manual: pele clara	acessibilidade cadeira de rodas homem homem em cadeira de rodas manual pele clara
👨🏻‍🦽‍➡	homem em cadeira de rodas manual: pele clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas manual para pele clara
👨🏻‍🫯‍👨🏼	homens lutando: pele clara e pele morena clara	combate esporte greco-romana homem livre luta lutador pele clara pele morena clara torneio
👨🏻‍🫯‍👨🏽	homens lutando: pele clara e pele morena	combate esporte greco-romana homem livre luta lutador pele clara pele morena torneio
👨🏻‍🫯‍👨🏾	homens lutando: pele clara e pele morena escura	combate esporte greco-romana homem livre luta lutador pele clara pele morena escura torneio
👨🏻‍🫯‍👨🏿	homens lutando: pele clara e pele escura	combate esporte greco-romana homem livre luta lutador pele clara pele escura torneio
👨🏼	homem: pele morena clara	adulto amigo homem irmão marido namorado pele morena clara
👨🏼‍⚕	homem profissional da saúde: pele morena clara	doutor enfermeiro homem homem profissional da saúde médico pele morena clara saúde terapeuta
👨🏼‍⚖	juiz: pele morena clara	balança homem juiz juíz justiça pele morena clara
👨🏼‍✈	piloto de avião homem: pele morena clara	avião homem pele morena clara piloto piloto de avião homem
👨🏼‍❤‍👨🏻	casal apaixonado: homem, homem, pele morena clara e pele clara	casal casal apaixonado casal com um coração coração homem pele clara pele morena clara pessoas romance
👨🏼‍❤‍👨🏼	casal apaixonado: homem, homem e pele morena clara	casal casal apaixonado casal com um coração coração homem pele morena clara pessoas romance
👨🏼‍❤‍👨🏽	casal apaixonado: homem, homem, pele morena clara e pele morena	casal casal apaixonado casal com um coração coração homem pele morena pele morena clara pessoas romance
👨🏼‍❤‍👨🏾	casal apaixonado: homem, homem, pele morena clara e pele morena escura	casal casal apaixonado casal com um coração coração homem pele morena clara pele morena escura pessoas romance
👨🏼‍❤‍👨🏿	casal apaixonado: homem, homem, pele morena clara e pele escura	casal casal apaixonado casal com um coração coração homem pele escura pele morena clara pessoas romance
👨🏼‍❤‍💋‍👨🏻	beijo: homem, homem, pele morena clara e pele clara	amor beijar beijo casal coração homem pele clara pele morena clara pessoas romance
👨🏼‍❤‍💋‍👨🏼	beijo: homem, homem e pele morena clara	amor beijar beijo casal coração homem pele morena clara pessoas romance
👨🏼‍❤‍💋‍👨🏽	beijo: homem, homem, pele morena clara e pele morena	amor beijar beijo casal coração homem pele morena pele morena clara pessoas romance
👨🏼‍❤‍💋‍👨🏾	beijo: homem, homem, pele morena clara e pele morena escura	amor beijar beijo casal coração homem pele morena clara pele morena escura pessoas romance
👨🏼‍❤‍💋‍👨🏿	beijo: homem, homem, pele morena clara e pele escura	amor beijar beijo casal coração homem pele escura pele morena clara pessoas romance
👨🏼‍🌾	fazendeiro: pele morena clara	agricultor fazendeiro homem jardineiro pele morena clara
👨🏼‍🍳	cozinheiro: pele morena clara	chef cozinheiro homem pele morena clara restaurante
👨🏼‍🍼	homem alimentando bebê: pele morena clara	alimentando amamentação amamentando amor bebê homem neném pai papai pele morena clara pessoa recém nascido recém-nascido
👨🏼‍🎓	estudante: pele morena clara	aluno colando grau estudante formando graduação homem pele morena clara
👨🏼‍🎤	cantor homem: pele morena clara	artista ator cantor homem pele morena clara pop rock
👨🏼‍🎨	artista plástico: pele morena clara	artista homem pele morena clara pintor pintura plástico quadros
👨🏼‍🏫	professor: pele morena clara	educador homem instrutor mestre pele morena clara professor
👨🏼‍🏭	operário: pele morena clara	fábrica homem indústria metalúrgico operário pele morena clara trabalhador
👨🏼‍🐰‍👨🏻	homens com orelhas de coelho: pele morena clara e pele clara	coelho dançarino festa homem meninos orelhas pele clara pele morena clara
👨🏼‍🐰‍👨🏽	homens com orelhas de coelho: pele morena clara e pele morena	coelho dançarino festa homem meninos orelhas pele morena pele morena clara
👨🏼‍🐰‍👨🏾	homens com orelhas de coelho: pele morena clara e pele morena escura	coelho dançarino festa homem meninos orelhas pele morena clara pele morena escura
👨🏼‍🐰‍👨🏿	homens com orelhas de coelho: pele morena clara e pele escura	coelho dançarino festa homem meninos orelhas pele escura pele morena clara
👨🏼‍💻	tecnólogo: pele morena clara	codificador computador criador desenvolvedor homem inventor pele morena clara programador software tecnólogo
👨🏼‍💼	funcionário de escritório: pele morena clara	arquiteto colarinho branco empresário escritório funcionário de escritório gerente homem pele morena clara
👨🏼‍🔧	mecânico: pele morena clara	eletricista encanador homem mecânico pele morena clara prestador de serviços
👨🏼‍🔬	cientista homem: pele morena clara	biólogo cientista homem físico homem pele morena clara professor químico
👨🏼‍🚀	astronauta homem: pele morena clara	astronauta homem espaço foguete homem pele morena clara
👨🏼‍🚒	bombeiro homem: pele morena clara	bombeiro caminhão corpo de bombeiros fogo homem incêndio pele morena clara
👨🏼‍🤝‍👨🏻	dois homens de mãos dadas: pele morena clara e pele clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele morena clara pessoas
👨🏼‍🤝‍👨🏽	dois homens de mãos dadas: pele morena clara e pele morena	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena pele morena clara pessoas
👨🏼‍🤝‍👨🏾	dois homens de mãos dadas: pele morena clara e pele morena escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena clara pele morena escura pessoas
👨🏼‍🤝‍👨🏿	dois homens de mãos dadas: pele morena clara e pele escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pele morena clara pessoas
👨🏼‍🦯	homem com bengala para cego: pele morena clara	accessibilidade cego homem homem com bengala para cego pele morena clara
👨🏼‍🦯‍➡	homem com bengala para cego: pele morena clara e de frente para a direita	a accessibilidade cego de direita frente homem homem com bengala para cego para pele morena clara
👨🏼‍🦰	homem: pele morena clara e cabelo vermelho	adulto amigo cabelo vermelho homem irmão marido namorado pele morena clara
👨🏼‍🦱	homem: pele morena clara e cabelo cacheado	adulto amigo cabelo cacheado homem irmão marido namorado pele morena clara
👨🏼‍🦲	homem: pele morena clara e careca	adulto amigo careca homem irmão marido namorado pele morena clara
👨🏼‍🦳	homem: pele morena clara e cabelo branco	adulto amigo cabelo branco homem irmão marido namorado pele morena clara
👨🏼‍🦼	homem em cadeira de rodas motorizada: pele morena clara	acessibilidade cadeira de rodas homem homem em cadeira de rodas motorizada pele morena clara
👨🏼‍🦼‍➡	homem em cadeira de rodas motorizada: pele morena clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas motorizada para pele morena clara
👨🏼‍🦽	homem em cadeira de rodas manual: pele morena clara	acessibilidade cadeira de rodas homem homem em cadeira de rodas manual pele morena clara
👨🏼‍🦽‍➡	homem em cadeira de rodas manual: pele morena clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas manual para pele morena clara
👨🏼‍🫯‍👨🏻	homens lutando: pele morena clara e pele clara	combate esporte greco-romana homem livre luta lutador pele clara pele morena clara torneio
👨🏼‍🫯‍👨🏽	homens lutando: pele morena clara e pele morena	combate esporte greco-romana homem livre luta lutador pele morena pele morena clara torneio
👨🏼‍🫯‍👨🏾	homens lutando: pele morena clara e pele morena escura	combate esporte greco-romana homem livre luta lutador pele morena clara pele morena escura torneio
👨🏼‍🫯‍👨🏿	homens lutando: pele morena clara e pele escura	combate esporte greco-romana homem livre luta lutador pele escura pele morena clara torneio
👨🏽	homem: pele morena	adulto amigo homem irmão marido namorado pele morena
👨🏽‍⚕	homem profissional da saúde: pele morena	doutor enfermeiro homem homem profissional da saúde médico pele morena saúde terapeuta
👨🏽‍⚖	juiz: pele morena	balança homem juiz juíz justiça pele morena
👨🏽‍✈	piloto de avião homem: pele morena	avião homem pele morena piloto piloto de avião homem
👨🏽‍❤‍👨🏻	casal apaixonado: homem, homem, pele morena e pele clara	casal casal apaixonado casal com um coração coração homem pele clara pele morena pessoas romance
👨🏽‍❤‍👨🏼	casal apaixonado: homem, homem, pele morena e pele morena clara	casal casal apaixonado casal com um coração coração homem pele morena pele morena clara pessoas romance
👨🏽‍❤‍👨🏽	casal apaixonado: homem, homem e pele morena	casal casal apaixonado casal com um coração coração homem pele morena pessoas romance
👨🏽‍❤‍👨🏾	casal apaixonado: homem, homem, pele morena e pele morena escura	casal casal apaixonado casal com um coração coração homem pele morena pele morena escura pessoas romance
👨🏽‍❤‍👨🏿	casal apaixonado: homem, homem, pele morena e pele escura	casal casal apaixonado casal com um coração coração homem pele escura pele morena pessoas romance
👨🏽‍❤‍💋‍👨🏻	beijo: homem, homem, pele morena e pele clara	amor beijar beijo casal coração homem pele clara pele morena pessoas romance
👨🏽‍❤‍💋‍👨🏼	beijo: homem, homem, pele morena e pele morena clara	amor beijar beijo casal coração homem pele morena pele morena clara pessoas romance
👨🏽‍❤‍💋‍👨🏽	beijo: homem, homem e pele morena	amor beijar beijo casal coração homem pele morena pessoas romance
👨🏽‍❤‍💋‍👨🏾	beijo: homem, homem, pele morena e pele morena escura	amor beijar beijo casal coração homem pele morena pele morena escura pessoas romance
👨🏽‍❤‍💋‍👨🏿	beijo: homem, homem, pele morena e pele escura	amor beijar beijo casal coração homem pele escura pele morena pessoas romance
👨🏽‍🌾	fazendeiro: pele morena	agricultor fazendeiro homem jardineiro pele morena
👨🏽‍🍳	cozinheiro: pele morena	chef cozinheiro homem pele morena restaurante
👨🏽‍🍼	homem alimentando bebê: pele morena	alimentando amamentação amamentando amor bebê homem neném pai papai pele morena pessoa recém nascido recém-nascido
👨🏽‍🎓	estudante: pele morena	aluno colando grau estudante formando graduação homem pele morena
👨🏽‍🎤	cantor homem: pele morena	artista ator cantor homem pele morena pop rock
👨🏽‍🎨	artista plástico: pele morena	artista homem pele morena pintor pintura plástico quadros
👨🏽‍🏫	professor: pele morena	educador homem instrutor mestre pele morena professor
👨🏽‍🏭	operário: pele morena	fábrica homem indústria metalúrgico operário pele morena trabalhador
👨🏽‍🐰‍👨🏻	homens com orelhas de coelho: pele morena e pele clara	coelho dançarino festa homem meninos orelhas pele clara pele morena
👨🏽‍🐰‍👨🏼	homens com orelhas de coelho: pele morena e pele morena clara	coelho dançarino festa homem meninos orelhas pele morena pele morena clara
👨🏽‍🐰‍👨🏾	homens com orelhas de coelho: pele morena e pele morena escura	coelho dançarino festa homem meninos orelhas pele morena pele morena escura
👨🏽‍🐰‍👨🏿	homens com orelhas de coelho: pele morena e pele escura	coelho dançarino festa homem meninos orelhas pele escura pele morena
👨🏽‍💻	tecnólogo: pele morena	codificador computador criador desenvolvedor homem inventor pele morena programador software tecnólogo
👨🏽‍💼	funcionário de escritório: pele morena	arquiteto colarinho branco empresário escritório funcionário de escritório gerente homem pele morena
👨🏽‍🔧	mecânico: pele morena	eletricista encanador homem mecânico pele morena prestador de serviços
👨🏽‍🔬	cientista homem: pele morena	biólogo cientista homem físico homem pele morena professor químico
👨🏽‍🚀	astronauta homem: pele morena	astronauta homem espaço foguete homem pele morena
👨🏽‍🚒	bombeiro homem: pele morena	bombeiro caminhão corpo de bombeiros fogo homem incêndio pele morena
👨🏽‍🤝‍👨🏻	dois homens de mãos dadas: pele morena e pele clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele morena pessoas
👨🏽‍🤝‍👨🏼	dois homens de mãos dadas: pele morena e pele morena clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena pele morena clara pessoas
👨🏽‍🤝‍👨🏾	dois homens de mãos dadas: pele morena e pele morena escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena pele morena escura pessoas
👨🏽‍🤝‍👨🏿	dois homens de mãos dadas: pele morena e pele escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pele morena pessoas
👨🏽‍🦯	homem com bengala para cego: pele morena	accessibilidade cego homem homem com bengala para cego pele morena
👨🏽‍🦯‍➡	homem com bengala para cego: pele morena e de frente para a direita	a accessibilidade cego de direita frente homem homem com bengala para cego para pele morena
👨🏽‍🦰	homem: pele morena e cabelo vermelho	adulto amigo cabelo vermelho homem irmão marido namorado pele morena
👨🏽‍🦱	homem: pele morena e cabelo cacheado	adulto amigo cabelo cacheado homem irmão marido namorado pele morena
👨🏽‍🦲	homem: pele morena e careca	adulto amigo careca homem irmão marido namorado pele morena
👨🏽‍🦳	homem: pele morena e cabelo branco	adulto amigo cabelo branco homem irmão marido namorado pele morena
👨🏽‍🦼	homem em cadeira de rodas motorizada: pele morena	acessibilidade cadeira de rodas homem homem em cadeira de rodas motorizada pele morena
👨🏽‍🦼‍➡	homem em cadeira de rodas motorizada: pele morena e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas motorizada para pele morena
👨🏽‍🦽	homem em cadeira de rodas manual: pele morena	acessibilidade cadeira de rodas homem homem em cadeira de rodas manual pele morena
👨🏽‍🦽‍➡	homem em cadeira de rodas manual: pele morena e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas manual para pele morena
👨🏽‍🫯‍👨🏻	homens lutando: pele morena e pele clara	combate esporte greco-romana homem livre luta lutador pele clara pele morena torneio
👨🏽‍🫯‍👨🏼	homens lutando: pele morena e pele morena clara	combate esporte greco-romana homem livre luta lutador pele morena pele morena clara torneio
👨🏽‍🫯‍👨🏾	homens lutando: pele morena e pele morena escura	combate esporte greco-romana homem livre luta lutador pele morena pele morena escura torneio
👨🏽‍🫯‍👨🏿	homens lutando: pele morena e pele escura	combate esporte greco-romana homem livre luta lutador pele escura pele morena torneio
👨🏾	homem: pele morena escura	adulto amigo homem irmão marido namorado pele morena escura
👨🏾‍⚕	homem profissional da saúde: pele morena escura	doutor enfermeiro homem homem profissional da saúde médico pele morena escura saúde terapeuta
👨🏾‍⚖	juiz: pele morena escura	balança homem juiz juíz justiça pele morena escura
👨🏾‍✈	piloto de avião homem: pele morena escura	avião homem pele morena escura piloto piloto de avião homem
👨🏾‍❤‍👨🏻	casal apaixonado: homem, homem, pele morena escura e pele clara	casal casal apaixonado casal com um coração coração homem pele clara pele morena escura pessoas romance
👨🏾‍❤‍👨🏼	casal apaixonado: homem, homem, pele morena escura e pele morena clara	casal casal apaixonado casal com um coração coração homem pele morena clara pele morena escura pessoas romance
👨🏾‍❤‍👨🏽	casal apaixonado: homem, homem, pele morena escura e pele morena	casal casal apaixonado casal com um coração coração homem pele morena pele morena escura pessoas romance
👨🏾‍❤‍👨🏾	casal apaixonado: homem, homem e pele morena escura	casal casal apaixonado casal com um coração coração homem pele morena escura pessoas romance
👨🏾‍❤‍👨🏿	casal apaixonado: homem, homem, pele morena escura e pele escura	casal casal apaixonado casal com um coração coração homem pele escura pele morena escura pessoas romance
👨🏾‍❤‍💋‍👨🏻	beijo: homem, homem, pele morena escura e pele clara	amor beijar beijo casal coração homem pele clara pele morena escura pessoas romance
👨🏾‍❤‍💋‍👨🏼	beijo: homem, homem, pele morena escura e pele morena clara	amor beijar beijo casal coração homem pele morena clara pele morena escura pessoas romance
👨🏾‍❤‍💋‍👨🏽	beijo: homem, homem, pele morena escura e pele morena	amor beijar beijo casal coração homem pele morena pele morena escura pessoas romance
👨🏾‍❤‍💋‍👨🏾	beijo: homem, homem e pele morena escura	amor beijar beijo casal coração homem pele morena escura pessoas romance
👨🏾‍❤‍💋‍👨🏿	beijo: homem, homem, pele morena escura e pele escura	amor beijar beijo casal coração homem pele escura pele morena escura pessoas romance
👨🏾‍🌾	fazendeiro: pele morena escura	agricultor fazendeiro homem jardineiro pele morena escura
👨🏾‍🍳	cozinheiro: pele morena escura	chef cozinheiro homem pele morena escura restaurante
👨🏾‍🍼	homem alimentando bebê: pele morena escura	alimentando amamentação amamentando amor bebê homem neném pai papai pele morena escura pessoa recém nascido recém-nascido
👨🏾‍🎓	estudante: pele morena escura	aluno colando grau estudante formando graduação homem pele morena escura
👨🏾‍🎤	cantor homem: pele morena escura	artista ator cantor homem pele morena escura pop rock
👨🏾‍🎨	artista plástico: pele morena escura	artista homem pele morena escura pintor pintura plástico quadros
👨🏾‍🏫	professor: pele morena escura	educador homem instrutor mestre pele morena escura professor
👨🏾‍🏭	operário: pele morena escura	fábrica homem indústria metalúrgico operário pele morena escura trabalhador
👨🏾‍🐰‍👨🏻	homens com orelhas de coelho: pele morena escura e pele clara	coelho dançarino festa homem meninos orelhas pele clara pele morena escura
👨🏾‍🐰‍👨🏼	homens com orelhas de coelho: pele morena escura e pele morena clara	coelho dançarino festa homem meninos orelhas pele morena clara pele morena escura
👨🏾‍🐰‍👨🏽	homens com orelhas de coelho: pele morena escura e pele morena	coelho dançarino festa homem meninos orelhas pele morena pele morena escura
👨🏾‍🐰‍👨🏿	homens com orelhas de coelho: pele morena escura e pele escura	coelho dançarino festa homem meninos orelhas pele escura pele morena escura
👨🏾‍💻	tecnólogo: pele morena escura	codificador computador criador desenvolvedor homem inventor pele morena escura programador software tecnólogo
👨🏾‍💼	funcionário de escritório: pele morena escura	arquiteto colarinho branco empresário escritório funcionário de escritório gerente homem pele morena escura
👨🏾‍🔧	mecânico: pele morena escura	eletricista encanador homem mecânico pele morena escura prestador de serviços
👨🏾‍🔬	cientista homem: pele morena escura	biólogo cientista homem físico homem pele morena escura professor químico
👨🏾‍🚀	astronauta homem: pele morena escura	astronauta homem espaço foguete homem pele morena escura
👨🏾‍🚒	bombeiro homem: pele morena escura	bombeiro caminhão corpo de bombeiros fogo homem incêndio pele morena escura
👨🏾‍🤝‍👨🏻	dois homens de mãos dadas: pele morena escura e pele clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele morena escura pessoas
👨🏾‍🤝‍👨🏼	dois homens de mãos dadas: pele morena escura e pele morena clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena clara pele morena escura pessoas
👨🏾‍🤝‍👨🏽	dois homens de mãos dadas: pele morena escura e pele morena	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena pele morena escura pessoas
👨🏾‍🤝‍👨🏿	dois homens de mãos dadas: pele morena escura e pele escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pele morena escura pessoas
👨🏾‍🦯	homem com bengala para cego: pele morena escura	accessibilidade cego homem homem com bengala para cego pele morena escura
👨🏾‍🦯‍➡	homem com bengala para cego: pele morena escura e de frente para a direita	a accessibilidade cego de direita frente homem homem com bengala para cego para pele morena escura
👨🏾‍🦰	homem: pele morena escura e cabelo vermelho	adulto amigo cabelo vermelho homem irmão marido namorado pele morena escura
👨🏾‍🦱	homem: pele morena escura e cabelo cacheado	adulto amigo cabelo cacheado homem irmão marido namorado pele morena escura
👨🏾‍🦲	homem: pele morena escura e careca	adulto amigo careca homem irmão marido namorado pele morena escura
👨🏾‍🦳	homem: pele morena escura e cabelo branco	adulto amigo cabelo branco homem irmão marido namorado pele morena escura
👨🏾‍🦼	homem em cadeira de rodas motorizada: pele morena escura	acessibilidade cadeira de rodas homem homem em cadeira de rodas motorizada pele morena escura
👨🏾‍🦼‍➡	homem em cadeira de rodas motorizada: pele morena escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas motorizada para pele morena escura
👨🏾‍🦽	homem em cadeira de rodas manual: pele morena escura	acessibilidade cadeira de rodas homem homem em cadeira de rodas manual pele morena escura
👨🏾‍🦽‍➡	homem em cadeira de rodas manual: pele morena escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas manual para pele morena escura
👨🏾‍🫯‍👨🏻	homens lutando: pele morena escura e pele clara	combate esporte greco-romana homem livre luta lutador pele clara pele morena escura torneio
👨🏾‍🫯‍👨🏼	homens lutando: pele morena escura e pele morena clara	combate esporte greco-romana homem livre luta lutador pele morena clara pele morena escura torneio
👨🏾‍🫯‍👨🏽	homens lutando: pele morena escura e pele morena	combate esporte greco-romana homem livre luta lutador pele morena pele morena escura torneio
👨🏾‍🫯‍👨🏿	homens lutando: pele morena escura e pele escura	combate esporte greco-romana homem livre luta lutador pele escura pele morena escura torneio
👨🏿	homem: pele escura	adulto amigo homem irmão marido namorado pele escura
👨🏿‍⚕	homem profissional da saúde: pele escura	doutor enfermeiro homem homem profissional da saúde médico pele escura saúde terapeuta
👨🏿‍⚖	juiz: pele escura	balança homem juiz juíz justiça pele escura
👨🏿‍✈	piloto de avião homem: pele escura	avião homem pele escura piloto piloto de avião homem
👨🏿‍❤‍👨🏻	casal apaixonado: homem, homem, pele escura e pele clara	casal casal apaixonado casal com um coração coração homem pele clara pele escura pessoas romance
👨🏿‍❤‍👨🏼	casal apaixonado: homem, homem, pele escura e pele morena clara	casal casal apaixonado casal com um coração coração homem pele escura pele morena clara pessoas romance
👨🏿‍❤‍👨🏽	casal apaixonado: homem, homem, pele escura e pele morena	casal casal apaixonado casal com um coração coração homem pele escura pele morena pessoas romance
👨🏿‍❤‍👨🏾	casal apaixonado: homem, homem, pele escura e pele morena escura	casal casal apaixonado casal com um coração coração homem pele escura pele morena escura pessoas romance
👨🏿‍❤‍👨🏿	casal apaixonado: homem, homem e pele escura	casal casal apaixonado casal com um coração coração homem pele escura pessoas romance
👨🏿‍❤‍💋‍👨🏻	beijo: homem, homem, pele escura e pele clara	amor beijar beijo casal coração homem pele clara pele escura pessoas romance
👨🏿‍❤‍💋‍👨🏼	beijo: homem, homem, pele escura e pele morena clara	amor beijar beijo casal coração homem pele escura pele morena clara pessoas romance
👨🏿‍❤‍💋‍👨🏽	beijo: homem, homem, pele escura e pele morena	amor beijar beijo casal coração homem pele escura pele morena pessoas romance
👨🏿‍❤‍💋‍👨🏾	beijo: homem, homem, pele escura e pele morena escura	amor beijar beijo casal coração homem pele escura pele morena escura pessoas romance
👨🏿‍❤‍💋‍👨🏿	beijo: homem, homem e pele escura	amor beijar beijo casal coração homem pele escura pessoas romance
👨🏿‍🌾	fazendeiro: pele escura	agricultor fazendeiro homem jardineiro pele escura
👨🏿‍🍳	cozinheiro: pele escura	chef cozinheiro homem pele escura restaurante
👨🏿‍🍼	homem alimentando bebê: pele escura	alimentando amamentação amamentando amor bebê homem neném pai papai pele escura pessoa recém nascido recém-nascido
👨🏿‍🎓	estudante: pele escura	aluno colando grau estudante formando graduação homem pele escura
👨🏿‍🎤	cantor homem: pele escura	artista ator cantor homem pele escura pop rock
👨🏿‍🎨	artista plástico: pele escura	artista homem pele escura pintor pintura plástico quadros
👨🏿‍🏫	professor: pele escura	educador homem instrutor mestre pele escura professor
👨🏿‍🏭	operário: pele escura	fábrica homem indústria metalúrgico operário pele escura trabalhador
👨🏿‍🐰‍👨🏻	homens com orelhas de coelho: pele escura e pele clara	coelho dançarino festa homem meninos orelhas pele clara pele escura
👨🏿‍🐰‍👨🏼	homens com orelhas de coelho: pele escura e pele morena clara	coelho dançarino festa homem meninos orelhas pele escura pele morena clara
👨🏿‍🐰‍👨🏽	homens com orelhas de coelho: pele escura e pele morena	coelho dançarino festa homem meninos orelhas pele escura pele morena
👨🏿‍🐰‍👨🏾	homens com orelhas de coelho: pele escura e pele morena escura	coelho dançarino festa homem meninos orelhas pele escura pele morena escura
👨🏿‍💻	tecnólogo: pele escura	codificador computador criador desenvolvedor homem inventor pele escura programador software tecnólogo
👨🏿‍💼	funcionário de escritório: pele escura	arquiteto colarinho branco empresário escritório funcionário de escritório gerente homem pele escura
👨🏿‍🔧	mecânico: pele escura	eletricista encanador homem mecânico pele escura prestador de serviços
👨🏿‍🔬	cientista homem: pele escura	biólogo cientista homem físico homem pele escura professor químico
👨🏿‍🚀	astronauta homem: pele escura	astronauta homem espaço foguete homem pele escura
👨🏿‍🚒	bombeiro homem: pele escura	bombeiro caminhão corpo de bombeiros fogo homem incêndio pele escura
👨🏿‍🤝‍👨🏻	dois homens de mãos dadas: pele escura e pele clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pele escura pessoas
👨🏿‍🤝‍👨🏼	dois homens de mãos dadas: pele escura e pele morena clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pele morena clara pessoas
👨🏿‍🤝‍👨🏽	dois homens de mãos dadas: pele escura e pele morena	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pele morena pessoas
👨🏿‍🤝‍👨🏾	dois homens de mãos dadas: pele escura e pele morena escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pele morena escura pessoas
👨🏿‍🦯	homem com bengala para cego: pele escura	accessibilidade cego homem homem com bengala para cego pele escura
👨🏿‍🦯‍➡	homem com bengala para cego: pele escura e de frente para a direita	a accessibilidade cego de direita frente homem homem com bengala para cego para pele escura
👨🏿‍🦰	homem: pele escura e cabelo vermelho	adulto amigo cabelo vermelho homem irmão marido namorado pele escura
👨🏿‍🦱	homem: pele escura e cabelo cacheado	adulto amigo cabelo cacheado homem irmão marido namorado pele escura
👨🏿‍🦲	homem: pele escura e careca	adulto amigo careca homem irmão marido namorado pele escura
👨🏿‍🦳	homem: pele escura e cabelo branco	adulto amigo cabelo branco homem irmão marido namorado pele escura
👨🏿‍🦼	homem em cadeira de rodas motorizada: pele escura	acessibilidade cadeira de rodas homem homem em cadeira de rodas motorizada pele escura
👨🏿‍🦼‍➡	homem em cadeira de rodas motorizada: pele escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas motorizada para pele escura
👨🏿‍🦽	homem em cadeira de rodas manual: pele escura	acessibilidade cadeira de rodas homem homem em cadeira de rodas manual pele escura
👨🏿‍🦽‍➡	homem em cadeira de rodas manual: pele escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente homem homem em cadeira de rodas manual para pele escura
👨🏿‍🫯‍👨🏻	homens lutando: pele escura e pele clara	combate esporte greco-romana homem livre luta lutador pele clara pele escura torneio
👨🏿‍🫯‍👨🏼	homens lutando: pele escura e pele morena clara	combate esporte greco-romana homem livre luta lutador pele escura pele morena clara torneio
👨🏿‍🫯‍👨🏽	homens lutando: pele escura e pele morena	combate esporte greco-romana homem livre luta lutador pele escura pele morena torneio
👨🏿‍🫯‍👨🏾	homens lutando: pele escura e pele morena escura	combate esporte greco-romana homem livre luta lutador pele escura pele morena escura torneio
👩	mulher	adulta garota guria loira menina mina mulher
👩‍⚕	mulher profissional da saúde	doutora enfermeira garota guria médica menina mulher mulher profissional da saúde saúde terapeuta
👩‍⚖	juíza	balança juíza justiça mulher
👩‍✈	piloto de avião mulher	avião garota guria mulher piloto piloto de avião mulher voando
👩‍❤‍👨	casal apaixonado: mulher e homem	casal casal apaixonado casal com um coração coração homem mulher pessoas romance
👩‍❤‍👩	casal apaixonado: mulher e mulher	casal casal apaixonado casal com um coração coração mulher pessoas romance
👩‍❤‍💋‍👨	beijo: mulher e homem	amor beijar beijo casal coração homem mulher pessoas romance
👩‍❤‍💋‍👩	beijo: mulher e mulher	amor beijar beijo casal coração mulher pessoas romance
👩‍🌾	fazendeira	agricultora fazendeira jardineira mulher
👩‍🍳	cozinheira	chef cozinheira mulher
👩‍🍼	mulher alimentando bebê	alimentando amamentação amamentando amor bebê mãe mamãe mulher nascido neném pessoa recém recém-nascido
👩‍🎓	aluna	aluna estudante formanda mulher
👩‍🎤	cantora	artista atriz cantora mulher pop rock
👩‍🎨	artista plástica	artista artista plástica mulher pintura
👩‍🏫	professora	instrutora mestra mulher professora
👩‍🏭	operária	fábrica indústria mulher operária trabalhadora
👩‍👦	família: mulher e menino	família filho mãe menino mulher pai pessoas um filho
👩‍👦‍👦	família: mulher, menino e menino	família filho mãe menino mulher pai pessoas um filho
👩‍👧	família: mulher e menina	família filho mãe menina mulher pai pessoas um filho
👩‍👧‍👦	família: mulher, menina e menino	família filho mãe menina menino mulher pai pessoas um filho
👩‍👧‍👧	família: mulher, menina e menina	família filho mãe menina mulher pai pessoas um filho
👩‍👩‍👦	família: mulher, mulher e menino	família filho mãe menino mulher pai pessoas um filho
👩‍👩‍👦‍👦	família: mulher, mulher, menino e menino	família filho mãe menino mulher pai pessoas um filho
👩‍👩‍👧	família: mulher, mulher e menina	família filho mãe menina mulher pai pessoas um filho
👩‍👩‍👧‍👦	família: mulher, mulher, menina e menino	família filho mãe menina menino mulher pai pessoas um filho
👩‍👩‍👧‍👧	família: mulher, mulher, menina e menina	família filho mãe menina mulher pai pessoas um filho
👩‍💻	tecnóloga	codificadora computador criadora desenvolvedora inventora mulher programadora software tecnóloga
👩‍💼	funcionária de escritório	arquiteta branco colarinho empresária escritório funcionária gerente mulher
👩‍🔧	mecânica	eletricista encanadora mecânica mulher prestadora de serviços
👩‍🔬	cientista mulher	bióloga cientista física mulher professora química
👩‍🚀	astronauta mulher	astronauta espaço foguete mulher
👩‍🚒	bombeira	bombeira caminhão corpo de bombeiros fogo incêndio mulher
👩‍🦯	mulher com bengala para cego	accessibilidade cega deficiência visual mulher mulher com bengala para cego
👩‍🦯‍➡	mulher com bengala para cego: de frente para a direita	a accessibilidade cega de deficiência visual direita frente mulher mulher com bengala para cego para
👩‍🦰	mulher: cabelo vermelho	adulta cabelo vermelho garota guria loira menina mina mulher
👩‍🦱	mulher: cabelo cacheado	adulta cabelo cacheado garota guria loira menina mina mulher
👩‍🦲	mulher: careca	adulta careca garota guria loira menina mina mulher
👩‍🦳	mulher: cabelo branco	adulta cabelo branco garota guria loira menina mina mulher
👩‍🦼	mulher em cadeira de rodas motorizada	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas motorizada
👩‍🦼‍➡	mulher em cadeira de rodas motorizada: de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas motorizada para
👩‍🦽	mulher em cadeira de rodas manual	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas manual
👩‍🦽‍➡	mulher em cadeira de rodas manual: de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas manual para
👩🏻	mulher: pele clara	adulta garota guria loira menina mina mulher pele clara
👩🏻‍⚕	mulher profissional da saúde: pele clara	doutora enfermeira garota guria médica menina mulher mulher profissional da saúde pele clara saúde terapeuta
👩🏻‍⚖	juíza: pele clara	balança juíza justiça mulher pele clara
👩🏻‍✈	piloto de avião mulher: pele clara	avião garota guria mulher pele clara piloto piloto de avião mulher voando
👩🏻‍❤‍👨🏻	casal apaixonado: mulher, homem e pele clara	casal casal apaixonado casal com um coração coração homem mulher pele clara pessoas romance
👩🏻‍❤‍👨🏼	casal apaixonado: mulher, homem, pele clara e pele morena clara	casal casal apaixonado casal com um coração coração homem mulher pele clara pele morena clara pessoas romance
👩🏻‍❤‍👨🏽	casal apaixonado: mulher, homem, pele clara e pele morena	casal casal apaixonado casal com um coração coração homem mulher pele clara pele morena pessoas romance
👩🏻‍❤‍👨🏾	casal apaixonado: mulher, homem, pele clara e pele morena escura	casal casal apaixonado casal com um coração coração homem mulher pele clara pele morena escura pessoas romance
👩🏻‍❤‍👨🏿	casal apaixonado: mulher, homem, pele clara e pele escura	casal casal apaixonado casal com um coração coração homem mulher pele clara pele escura pessoas romance
👩🏻‍❤‍👩🏻	casal apaixonado: mulher, mulher e pele clara	casal casal apaixonado casal com um coração coração mulher pele clara pessoas romance
👩🏻‍❤‍👩🏼	casal apaixonado: mulher, mulher, pele clara e pele morena clara	casal casal apaixonado casal com um coração coração mulher pele clara pele morena clara pessoas romance
👩🏻‍❤‍👩🏽	casal apaixonado: mulher, mulher, pele clara e pele morena	casal casal apaixonado casal com um coração coração mulher pele clara pele morena pessoas romance
👩🏻‍❤‍👩🏾	casal apaixonado: mulher, mulher, pele clara e pele morena escura	casal casal apaixonado casal com um coração coração mulher pele clara pele morena escura pessoas romance
👩🏻‍❤‍👩🏿	casal apaixonado: mulher, mulher, pele clara e pele escura	casal casal apaixonado casal com um coração coração mulher pele clara pele escura pessoas romance
👩🏻‍❤‍💋‍👨🏻	beijo: mulher, homem e pele clara	amor beijar beijo casal coração homem mulher pele clara pessoas romance
👩🏻‍❤‍💋‍👨🏼	beijo: mulher, homem, pele clara e pele morena clara	amor beijar beijo casal coração homem mulher pele clara pele morena clara pessoas romance
👩🏻‍❤‍💋‍👨🏽	beijo: mulher, homem, pele clara e pele morena	amor beijar beijo casal coração homem mulher pele clara pele morena pessoas romance
👩🏻‍❤‍💋‍👨🏾	beijo: mulher, homem, pele clara e pele morena escura	amor beijar beijo casal coração homem mulher pele clara pele morena escura pessoas romance
👩🏻‍❤‍💋‍👨🏿	beijo: mulher, homem, pele clara e pele escura	amor beijar beijo casal coração homem mulher pele clara pele escura pessoas romance
👩🏻‍❤‍💋‍👩🏻	beijo: mulher, mulher e pele clara	amor beijar beijo casal coração mulher pele clara pessoas romance
👩🏻‍❤‍💋‍👩🏼	beijo: mulher, mulher, pele clara e pele morena clara	amor beijar beijo casal coração mulher pele clara pele morena clara pessoas romance
👩🏻‍❤‍💋‍👩🏽	beijo: mulher, mulher, pele clara e pele morena	amor beijar beijo casal coração mulher pele clara pele morena pessoas romance
👩🏻‍❤‍💋‍👩🏾	beijo: mulher, mulher, pele clara e pele morena escura	amor beijar beijo casal coração mulher pele clara pele morena escura pessoas romance
👩🏻‍❤‍💋‍👩🏿	beijo: mulher, mulher, pele clara e pele escura	amor beijar beijo casal coração mulher pele clara pele escura pessoas romance
👩🏻‍🌾	fazendeira: pele clara	agricultora fazendeira jardineira mulher pele clara
👩🏻‍🍳	cozinheira: pele clara	chef cozinheira mulher pele clara
👩🏻‍🍼	mulher alimentando bebê: pele clara	alimentando amamentação amamentando amor bebê mãe mamãe mulher nascido neném pele clara pessoa recém recém-nascido
👩🏻‍🎓	aluna: pele clara	aluna estudante formanda mulher pele clara
👩🏻‍🎤	cantora: pele clara	artista atriz cantora mulher pele clara pop rock
👩🏻‍🎨	artista plástica: pele clara	artista artista plástica mulher pele clara pintura
👩🏻‍🏫	professora: pele clara	instrutora mestra mulher pele clara professora
👩🏻‍🏭	operária: pele clara	fábrica indústria mulher operária pele clara trabalhadora
👩🏻‍🐰‍👩🏼	mulheres com orelhas de coelho: pele clara e pele morena clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele morena clara
👩🏻‍🐰‍👩🏽	mulheres com orelhas de coelho: pele clara e pele morena	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele morena
👩🏻‍🐰‍👩🏾	mulheres com orelhas de coelho: pele clara e pele morena escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele morena escura
👩🏻‍🐰‍👩🏿	mulheres com orelhas de coelho: pele clara e pele escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele escura
👩🏻‍💻	tecnóloga: pele clara	codificadora computador criadora desenvolvedora inventora mulher pele clara programadora software tecnóloga
👩🏻‍💼	funcionária de escritório: pele clara	arquiteta branco colarinho empresária escritório funcionária gerente mulher pele clara
👩🏻‍🔧	mecânica: pele clara	eletricista encanadora mecânica mulher pele clara prestadora de serviços
👩🏻‍🔬	cientista mulher: pele clara	bióloga cientista física mulher pele clara professora química
👩🏻‍🚀	astronauta mulher: pele clara	astronauta espaço foguete mulher pele clara
👩🏻‍🚒	bombeira: pele clara	bombeira caminhão corpo de bombeiros fogo incêndio mulher pele clara
👩🏻‍🤝‍👨🏼	homem e mulher de mãos dadas: pele clara e pele morena clara	amigos casal homem mãos dadas mulher pele clara pele morena clara pessoas
👩🏻‍🤝‍👨🏽	homem e mulher de mãos dadas: pele clara e pele morena	amigos casal homem mãos dadas mulher pele clara pele morena pessoas
👩🏻‍🤝‍👨🏾	homem e mulher de mãos dadas: pele clara e pele morena escura	amigos casal homem mãos dadas mulher pele clara pele morena escura pessoas
👩🏻‍🤝‍👨🏿	homem e mulher de mãos dadas: pele clara e pele escura	amigos casal homem mãos dadas mulher pele clara pele escura pessoas
👩🏻‍🤝‍👩🏼	duas mulheres de mãos dadas: pele clara e pele morena clara	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele morena clara pessoa
👩🏻‍🤝‍👩🏽	duas mulheres de mãos dadas: pele clara e pele morena	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele morena pessoa
👩🏻‍🤝‍👩🏾	duas mulheres de mãos dadas: pele clara e pele morena escura	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele morena escura pessoa
👩🏻‍🤝‍👩🏿	duas mulheres de mãos dadas: pele clara e pele escura	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele escura pessoa
👩🏻‍🦯	mulher com bengala para cego: pele clara	accessibilidade cega deficiência visual mulher mulher com bengala para cego pele clara
👩🏻‍🦯‍➡	mulher com bengala para cego: pele clara e de frente para a direita	a accessibilidade cega de deficiência visual direita frente mulher mulher com bengala para cego para pele clara
👩🏻‍🦰	mulher: pele clara e cabelo vermelho	adulta cabelo vermelho garota guria loira menina mina mulher pele clara
👩🏻‍🦱	mulher: pele clara e cabelo cacheado	adulta cabelo cacheado garota guria loira menina mina mulher pele clara
👩🏻‍🦲	mulher: pele clara e careca	adulta careca garota guria loira menina mina mulher pele clara
👩🏻‍🦳	mulher: pele clara e cabelo branco	adulta cabelo branco garota guria loira menina mina mulher pele clara
👩🏻‍🦼	mulher em cadeira de rodas motorizada: pele clara	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas motorizada pele clara
👩🏻‍🦼‍➡	mulher em cadeira de rodas motorizada: pele clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas motorizada para pele clara
👩🏻‍🦽	mulher em cadeira de rodas manual: pele clara	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas manual pele clara
👩🏻‍🦽‍➡	mulher em cadeira de rodas manual: pele clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas manual para pele clara
👩🏻‍🫯‍👩🏼	mulheres lutando: pele clara e pele morena clara	combate esporte greco-romana livre luta lutadora mulher pele clara pele morena clara torneio
👩🏻‍🫯‍👩🏽	mulheres lutando: pele clara e pele morena	combate esporte greco-romana livre luta lutadora mulher pele clara pele morena torneio
👩🏻‍🫯‍👩🏾	mulheres lutando: pele clara e pele morena escura	combate esporte greco-romana livre luta lutadora mulher pele clara pele morena escura torneio
👩🏻‍🫯‍👩🏿	mulheres lutando: pele clara e pele escura	combate esporte greco-romana livre luta lutadora mulher pele clara pele escura torneio
👩🏼	mulher: pele morena clara	adulta garota guria loira menina mina mulher pele morena clara
👩🏼‍⚕	mulher profissional da saúde: pele morena clara	doutora enfermeira garota guria médica menina mulher mulher profissional da saúde pele morena clara saúde terapeuta
👩🏼‍⚖	juíza: pele morena clara	balança juíza justiça mulher pele morena clara
👩🏼‍✈	piloto de avião mulher: pele morena clara	avião garota guria mulher pele morena clara piloto piloto de avião mulher voando
👩🏼‍❤‍👨🏻	casal apaixonado: mulher, homem, pele morena clara e pele clara	casal casal apaixonado casal com um coração coração homem mulher pele clara pele morena clara pessoas romance
👩🏼‍❤‍👨🏼	casal apaixonado: mulher, homem e pele morena clara	casal casal apaixonado casal com um coração coração homem mulher pele morena clara pessoas romance
👩🏼‍❤‍👨🏽	casal apaixonado: mulher, homem, pele morena clara e pele morena	casal casal apaixonado casal com um coração coração homem mulher pele morena pele morena clara pessoas romance
👩🏼‍❤‍👨🏾	casal apaixonado: mulher, homem, pele morena clara e pele morena escura	casal casal apaixonado casal com um coração coração homem mulher pele morena clara pele morena escura pessoas romance
👩🏼‍❤‍👨🏿	casal apaixonado: mulher, homem, pele morena clara e pele escura	casal casal apaixonado casal com um coração coração homem mulher pele escura pele morena clara pessoas romance
👩🏼‍❤‍👩🏻	casal apaixonado: mulher, mulher, pele morena clara e pele clara	casal casal apaixonado casal com um coração coração mulher pele clara pele morena clara pessoas romance
👩🏼‍❤‍👩🏼	casal apaixonado: mulher, mulher e pele morena clara	casal casal apaixonado casal com um coração coração mulher pele morena clara pessoas romance
👩🏼‍❤‍👩🏽	casal apaixonado: mulher, mulher, pele morena clara e pele morena	casal casal apaixonado casal com um coração coração mulher pele morena pele morena clara pessoas romance
👩🏼‍❤‍👩🏾	casal apaixonado: mulher, mulher, pele morena clara e pele morena escura	casal casal apaixonado casal com um coração coração mulher pele morena clara pele morena escura pessoas romance
👩🏼‍❤‍👩🏿	casal apaixonado: mulher, mulher, pele morena clara e pele escura	casal casal apaixonado casal com um coração coração mulher pele escura pele morena clara pessoas romance
👩🏼‍❤‍💋‍👨🏻	beijo: mulher, homem, pele morena clara e pele clara	amor beijar beijo casal coração homem mulher pele clara pele morena clara pessoas romance
👩🏼‍❤‍💋‍👨🏼	beijo: mulher, homem e pele morena clara	amor beijar beijo casal coração homem mulher pele morena clara pessoas romance
👩🏼‍❤‍💋‍👨🏽	beijo: mulher, homem, pele morena clara e pele morena	amor beijar beijo casal coração homem mulher pele morena pele morena clara pessoas romance
👩🏼‍❤‍💋‍👨🏾	beijo: mulher, homem, pele morena clara e pele morena escura	amor beijar beijo casal coração homem mulher pele morena clara pele morena escura pessoas romance
👩🏼‍❤‍💋‍👨🏿	beijo: mulher, homem, pele morena clara e pele escura	amor beijar beijo casal coração homem mulher pele escura pele morena clara pessoas romance
👩🏼‍❤‍💋‍👩🏻	beijo: mulher, mulher, pele morena clara e pele clara	amor beijar beijo casal coração mulher pele clara pele morena clara pessoas romance
👩🏼‍❤‍💋‍👩🏼	beijo: mulher, mulher e pele morena clara	amor beijar beijo casal coração mulher pele morena clara pessoas romance
👩🏼‍❤‍💋‍👩🏽	beijo: mulher, mulher, pele morena clara e pele morena	amor beijar beijo casal coração mulher pele morena pele morena clara pessoas romance
👩🏼‍❤‍💋‍👩🏾	beijo: mulher, mulher, pele morena clara e pele morena escura	amor beijar beijo casal coração mulher pele morena clara pele morena escura pessoas romance
👩🏼‍❤‍💋‍👩🏿	beijo: mulher, mulher, pele morena clara e pele escura	amor beijar beijo casal coração mulher pele escura pele morena clara pessoas romance
👩🏼‍🌾	fazendeira: pele morena clara	agricultora fazendeira jardineira mulher pele morena clara
👩🏼‍🍳	cozinheira: pele morena clara	chef cozinheira mulher pele morena clara
👩🏼‍🍼	mulher alimentando bebê: pele morena clara	alimentando amamentação amamentando amor bebê mãe mamãe mulher nascido neném pele morena clara pessoa recém recém-nascido
👩🏼‍🎓	aluna: pele morena clara	aluna estudante formanda mulher pele morena clara
👩🏼‍🎤	cantora: pele morena clara	artista atriz cantora mulher pele morena clara pop rock
👩🏼‍🎨	artista plástica: pele morena clara	artista artista plástica mulher pele morena clara pintura
👩🏼‍🏫	professora: pele morena clara	instrutora mestra mulher pele morena clara professora
👩🏼‍🏭	operária: pele morena clara	fábrica indústria mulher operária pele morena clara trabalhadora
👩🏼‍🐰‍👩🏻	mulheres com orelhas de coelho: pele morena clara e pele clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele morena clara
👩🏼‍🐰‍👩🏽	mulheres com orelhas de coelho: pele morena clara e pele morena	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena pele morena clara
👩🏼‍🐰‍👩🏾	mulheres com orelhas de coelho: pele morena clara e pele morena escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena clara pele morena escura
👩🏼‍🐰‍👩🏿	mulheres com orelhas de coelho: pele morena clara e pele escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura pele morena clara
👩🏼‍💻	tecnóloga: pele morena clara	codificadora computador criadora desenvolvedora inventora mulher pele morena clara programadora software tecnóloga
👩🏼‍💼	funcionária de escritório: pele morena clara	arquiteta branco colarinho empresária escritório funcionária gerente mulher pele morena clara
👩🏼‍🔧	mecânica: pele morena clara	eletricista encanadora mecânica mulher pele morena clara prestadora de serviços
👩🏼‍🔬	cientista mulher: pele morena clara	bióloga cientista física mulher pele morena clara professora química
👩🏼‍🚀	astronauta mulher: pele morena clara	astronauta espaço foguete mulher pele morena clara
👩🏼‍🚒	bombeira: pele morena clara	bombeira caminhão corpo de bombeiros fogo incêndio mulher pele morena clara
👩🏼‍🤝‍👨🏻	homem e mulher de mãos dadas: pele morena clara e pele clara	amigos casal homem mãos dadas mulher pele clara pele morena clara pessoas
👩🏼‍🤝‍👨🏽	homem e mulher de mãos dadas: pele morena clara e pele morena	amigos casal homem mãos dadas mulher pele morena pele morena clara pessoas
👩🏼‍🤝‍👨🏾	homem e mulher de mãos dadas: pele morena clara e pele morena escura	amigos casal homem mãos dadas mulher pele morena clara pele morena escura pessoas
👩🏼‍🤝‍👨🏿	homem e mulher de mãos dadas: pele morena clara e pele escura	amigos casal homem mãos dadas mulher pele escura pele morena clara pessoas
👩🏼‍🤝‍👩🏻	duas mulheres de mãos dadas: pele morena clara e pele clara	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele morena clara pessoa
👩🏼‍🤝‍👩🏽	duas mulheres de mãos dadas: pele morena clara e pele morena	amigas casal dadas gêmeas mãos parceiras parceria pele morena pele morena clara pessoa
👩🏼‍🤝‍👩🏾	duas mulheres de mãos dadas: pele morena clara e pele morena escura	amigas casal dadas gêmeas mãos parceiras parceria pele morena clara pele morena escura pessoa
👩🏼‍🤝‍👩🏿	duas mulheres de mãos dadas: pele morena clara e pele escura	amigas casal dadas gêmeas mãos parceiras parceria pele escura pele morena clara pessoa
👩🏼‍🦯	mulher com bengala para cego: pele morena clara	accessibilidade cega deficiência visual mulher mulher com bengala para cego pele morena clara
👩🏼‍🦯‍➡	mulher com bengala para cego: pele morena clara e de frente para a direita	a accessibilidade cega de deficiência visual direita frente mulher mulher com bengala para cego para pele morena clara
👩🏼‍🦰	mulher: pele morena clara e cabelo vermelho	adulta cabelo vermelho garota guria loira menina mina mulher pele morena clara
👩🏼‍🦱	mulher: pele morena clara e cabelo cacheado	adulta cabelo cacheado garota guria loira menina mina mulher pele morena clara
👩🏼‍🦲	mulher: pele morena clara e careca	adulta careca garota guria loira menina mina mulher pele morena clara
👩🏼‍🦳	mulher: pele morena clara e cabelo branco	adulta cabelo branco garota guria loira menina mina mulher pele morena clara
👩🏼‍🦼	mulher em cadeira de rodas motorizada: pele morena clara	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas motorizada pele morena clara
👩🏼‍🦼‍➡	mulher em cadeira de rodas motorizada: pele morena clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas motorizada para pele morena clara
👩🏼‍🦽	mulher em cadeira de rodas manual: pele morena clara	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas manual pele morena clara
👩🏼‍🦽‍➡	mulher em cadeira de rodas manual: pele morena clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas manual para pele morena clara
👩🏼‍🫯‍👩🏻	mulheres lutando: pele morena clara e pele clara	combate esporte greco-romana livre luta lutadora mulher pele clara pele morena clara torneio
👩🏼‍🫯‍👩🏽	mulheres lutando: pele morena clara e pele morena	combate esporte greco-romana livre luta lutadora mulher pele morena pele morena clara torneio
👩🏼‍🫯‍👩🏾	mulheres lutando: pele morena clara e pele morena escura	combate esporte greco-romana livre luta lutadora mulher pele morena clara pele morena escura torneio
👩🏼‍🫯‍👩🏿	mulheres lutando: pele morena clara e pele escura	combate esporte greco-romana livre luta lutadora mulher pele escura pele morena clara torneio
👩🏽	mulher: pele morena	adulta garota guria loira menina mina mulher pele morena
👩🏽‍⚕	mulher profissional da saúde: pele morena	doutora enfermeira garota guria médica menina mulher mulher profissional da saúde pele morena saúde terapeuta
👩🏽‍⚖	juíza: pele morena	balança juíza justiça mulher pele morena
👩🏽‍✈	piloto de avião mulher: pele morena	avião garota guria mulher pele morena piloto piloto de avião mulher voando
👩🏽‍❤‍👨🏻	casal apaixonado: mulher, homem, pele morena e pele clara	casal casal apaixonado casal com um coração coração homem mulher pele clara pele morena pessoas romance
👩🏽‍❤‍👨🏼	casal apaixonado: mulher, homem, pele morena e pele morena clara	casal casal apaixonado casal com um coração coração homem mulher pele morena pele morena clara pessoas romance
👩🏽‍❤‍👨🏽	casal apaixonado: mulher, homem e pele morena	casal casal apaixonado casal com um coração coração homem mulher pele morena pessoas romance
👩🏽‍❤‍👨🏾	casal apaixonado: mulher, homem, pele morena e pele morena escura	casal casal apaixonado casal com um coração coração homem mulher pele morena pele morena escura pessoas romance
👩🏽‍❤‍👨🏿	casal apaixonado: mulher, homem, pele morena e pele escura	casal casal apaixonado casal com um coração coração homem mulher pele escura pele morena pessoas romance
👩🏽‍❤‍👩🏻	casal apaixonado: mulher, mulher, pele morena e pele clara	casal casal apaixonado casal com um coração coração mulher pele clara pele morena pessoas romance
👩🏽‍❤‍👩🏼	casal apaixonado: mulher, mulher, pele morena e pele morena clara	casal casal apaixonado casal com um coração coração mulher pele morena pele morena clara pessoas romance
👩🏽‍❤‍👩🏽	casal apaixonado: mulher, mulher e pele morena	casal casal apaixonado casal com um coração coração mulher pele morena pessoas romance
👩🏽‍❤‍👩🏾	casal apaixonado: mulher, mulher, pele morena e pele morena escura	casal casal apaixonado casal com um coração coração mulher pele morena pele morena escura pessoas romance
👩🏽‍❤‍👩🏿	casal apaixonado: mulher, mulher, pele morena e pele escura	casal casal apaixonado casal com um coração coração mulher pele escura pele morena pessoas romance
👩🏽‍❤‍💋‍👨🏻	beijo: mulher, homem, pele morena e pele clara	amor beijar beijo casal coração homem mulher pele clara pele morena pessoas romance
👩🏽‍❤‍💋‍👨🏼	beijo: mulher, homem, pele morena e pele morena clara	amor beijar beijo casal coração homem mulher pele morena pele morena clara pessoas romance
👩🏽‍❤‍💋‍👨🏽	beijo: mulher, homem e pele morena	amor beijar beijo casal coração homem mulher pele morena pessoas romance
👩🏽‍❤‍💋‍👨🏾	beijo: mulher, homem, pele morena e pele morena escura	amor beijar beijo casal coração homem mulher pele morena pele morena escura pessoas romance
👩🏽‍❤‍💋‍👨🏿	beijo: mulher, homem, pele morena e pele escura	amor beijar beijo casal coração homem mulher pele escura pele morena pessoas romance
👩🏽‍❤‍💋‍👩🏻	beijo: mulher, mulher, pele morena e pele clara	amor beijar beijo casal coração mulher pele clara pele morena pessoas romance
👩🏽‍❤‍💋‍👩🏼	beijo: mulher, mulher, pele morena e pele morena clara	amor beijar beijo casal coração mulher pele morena pele morena clara pessoas romance
👩🏽‍❤‍💋‍👩🏽	beijo: mulher, mulher e pele morena	amor beijar beijo casal coração mulher pele morena pessoas romance
👩🏽‍❤‍💋‍👩🏾	beijo: mulher, mulher, pele morena e pele morena escura	amor beijar beijo casal coração mulher pele morena pele morena escura pessoas romance
👩🏽‍❤‍💋‍👩🏿	beijo: mulher, mulher, pele morena e pele escura	amor beijar beijo casal coração mulher pele escura pele morena pessoas romance
👩🏽‍🌾	fazendeira: pele morena	agricultora fazendeira jardineira mulher pele morena
👩🏽‍🍳	cozinheira: pele morena	chef cozinheira mulher pele morena
👩🏽‍🍼	mulher alimentando bebê: pele morena	alimentando amamentação amamentando amor bebê mãe mamãe mulher nascido neném pele morena pessoa recém recém-nascido
👩🏽‍🎓	aluna: pele morena	aluna estudante formanda mulher pele morena
👩🏽‍🎤	cantora: pele morena	artista atriz cantora mulher pele morena pop rock
👩🏽‍🎨	artista plástica: pele morena	artista artista plástica mulher pele morena pintura
👩🏽‍🏫	professora: pele morena	instrutora mestra mulher pele morena professora
👩🏽‍🏭	operária: pele morena	fábrica indústria mulher operária pele morena trabalhadora
👩🏽‍🐰‍👩🏻	mulheres com orelhas de coelho: pele morena e pele clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele morena
👩🏽‍🐰‍👩🏼	mulheres com orelhas de coelho: pele morena e pele morena clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena pele morena clara
👩🏽‍🐰‍👩🏾	mulheres com orelhas de coelho: pele morena e pele morena escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena pele morena escura
👩🏽‍🐰‍👩🏿	mulheres com orelhas de coelho: pele morena e pele escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura pele morena
👩🏽‍💻	tecnóloga: pele morena	codificadora computador criadora desenvolvedora inventora mulher pele morena programadora software tecnóloga
👩🏽‍💼	funcionária de escritório: pele morena	arquiteta branco colarinho empresária escritório funcionária gerente mulher pele morena
👩🏽‍🔧	mecânica: pele morena	eletricista encanadora mecânica mulher pele morena prestadora de serviços
👩🏽‍🔬	cientista mulher: pele morena	bióloga cientista física mulher pele morena professora química
👩🏽‍🚀	astronauta mulher: pele morena	astronauta espaço foguete mulher pele morena
👩🏽‍🚒	bombeira: pele morena	bombeira caminhão corpo de bombeiros fogo incêndio mulher pele morena
👩🏽‍🤝‍👨🏻	homem e mulher de mãos dadas: pele morena e pele clara	amigos casal homem mãos dadas mulher pele clara pele morena pessoas
👩🏽‍🤝‍👨🏼	homem e mulher de mãos dadas: pele morena e pele morena clara	amigos casal homem mãos dadas mulher pele morena pele morena clara pessoas
👩🏽‍🤝‍👨🏾	homem e mulher de mãos dadas: pele morena e pele morena escura	amigos casal homem mãos dadas mulher pele morena pele morena escura pessoas
👩🏽‍🤝‍👨🏿	homem e mulher de mãos dadas: pele morena e pele escura	amigos casal homem mãos dadas mulher pele escura pele morena pessoas
👩🏽‍🤝‍👩🏻	duas mulheres de mãos dadas: pele morena e pele clara	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele morena pessoa
👩🏽‍🤝‍👩🏼	duas mulheres de mãos dadas: pele morena e pele morena clara	amigas casal dadas gêmeas mãos parceiras parceria pele morena pele morena clara pessoa
👩🏽‍🤝‍👩🏾	duas mulheres de mãos dadas: pele morena e pele morena escura	amigas casal dadas gêmeas mãos parceiras parceria pele morena pele morena escura pessoa
👩🏽‍🤝‍👩🏿	duas mulheres de mãos dadas: pele morena e pele escura	amigas casal dadas gêmeas mãos parceiras parceria pele escura pele morena pessoa
👩🏽‍🦯	mulher com bengala para cego: pele morena	accessibilidade cega deficiência visual mulher mulher com bengala para cego pele morena
👩🏽‍🦯‍➡	mulher com bengala para cego: pele morena e de frente para a direita	a accessibilidade cega de deficiência visual direita frente mulher mulher com bengala para cego para pele morena
👩🏽‍🦰	mulher: pele morena e cabelo vermelho	adulta cabelo vermelho garota guria loira menina mina mulher pele morena
👩🏽‍🦱	mulher: pele morena e cabelo cacheado	adulta cabelo cacheado garota guria loira menina mina mulher pele morena
👩🏽‍🦲	mulher: pele morena e careca	adulta careca garota guria loira menina mina mulher pele morena
👩🏽‍🦳	mulher: pele morena e cabelo branco	adulta cabelo branco garota guria loira menina mina mulher pele morena
👩🏽‍🦼	mulher em cadeira de rodas motorizada: pele morena	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas motorizada pele morena
👩🏽‍🦼‍➡	mulher em cadeira de rodas motorizada: pele morena e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas motorizada para pele morena
👩🏽‍🦽	mulher em cadeira de rodas manual: pele morena	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas manual pele morena
👩🏽‍🦽‍➡	mulher em cadeira de rodas manual: pele morena e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas manual para pele morena
👩🏽‍🫯‍👩🏻	mulheres lutando: pele morena e pele clara	combate esporte greco-romana livre luta lutadora mulher pele clara pele morena torneio
👩🏽‍🫯‍👩🏼	mulheres lutando: pele morena e pele morena clara	combate esporte greco-romana livre luta lutadora mulher pele morena pele morena clara torneio
👩🏽‍🫯‍👩🏾	mulheres lutando: pele morena e pele morena escura	combate esporte greco-romana livre luta lutadora mulher pele morena pele morena escura torneio
👩🏽‍🫯‍👩🏿	mulheres lutando: pele morena e pele escura	combate esporte greco-romana livre luta lutadora mulher pele escura pele morena torneio
👩🏾	mulher: pele morena escura	adulta garota guria loira menina mina mulher pele morena escura
👩🏾‍⚕	mulher profissional da saúde: pele morena escura	doutora enfermeira garota guria médica menina mulher mulher profissional da saúde pele morena escura saúde terapeuta
👩🏾‍⚖	juíza: pele morena escura	balança juíza justiça mulher pele morena escura
👩🏾‍✈	piloto de avião mulher: pele morena escura	avião garota guria mulher pele morena escura piloto piloto de avião mulher voando
👩🏾‍❤‍👨🏻	casal apaixonado: mulher, homem, pele morena escura e pele clara	casal casal apaixonado casal com um coração coração homem mulher pele clara pele morena escura pessoas romance
👩🏾‍❤‍👨🏼	casal apaixonado: mulher, homem, pele morena escura e pele morena clara	casal casal apaixonado casal com um coração coração homem mulher pele morena clara pele morena escura pessoas romance
👩🏾‍❤‍👨🏽	casal apaixonado: mulher, homem, pele morena escura e pele morena	casal casal apaixonado casal com um coração coração homem mulher pele morena pele morena escura pessoas romance
👩🏾‍❤‍👨🏾	casal apaixonado: mulher, homem e pele morena escura	casal casal apaixonado casal com um coração coração homem mulher pele morena escura pessoas romance
👩🏾‍❤‍👨🏿	casal apaixonado: mulher, homem, pele morena escura e pele escura	casal casal apaixonado casal com um coração coração homem mulher pele escura pele morena escura pessoas romance
👩🏾‍❤‍👩🏻	casal apaixonado: mulher, mulher, pele morena escura e pele clara	casal casal apaixonado casal com um coração coração mulher pele clara pele morena escura pessoas romance
👩🏾‍❤‍👩🏼	casal apaixonado: mulher, mulher, pele morena escura e pele morena clara	casal casal apaixonado casal com um coração coração mulher pele morena clara pele morena escura pessoas romance
👩🏾‍❤‍👩🏽	casal apaixonado: mulher, mulher, pele morena escura e pele morena	casal casal apaixonado casal com um coração coração mulher pele morena pele morena escura pessoas romance
👩🏾‍❤‍👩🏾	casal apaixonado: mulher, mulher e pele morena escura	casal casal apaixonado casal com um coração coração mulher pele morena escura pessoas romance
👩🏾‍❤‍👩🏿	casal apaixonado: mulher, mulher, pele morena escura e pele escura	casal casal apaixonado casal com um coração coração mulher pele escura pele morena escura pessoas romance
👩🏾‍❤‍💋‍👨🏻	beijo: mulher, homem, pele morena escura e pele clara	amor beijar beijo casal coração homem mulher pele clara pele morena escura pessoas romance
👩🏾‍❤‍💋‍👨🏼	beijo: mulher, homem, pele morena escura e pele morena clara	amor beijar beijo casal coração homem mulher pele morena clara pele morena escura pessoas romance
👩🏾‍❤‍💋‍👨🏽	beijo: mulher, homem, pele morena escura e pele morena	amor beijar beijo casal coração homem mulher pele morena pele morena escura pessoas romance
👩🏾‍❤‍💋‍👨🏾	beijo: mulher, homem e pele morena escura	amor beijar beijo casal coração homem mulher pele morena escura pessoas romance
👩🏾‍❤‍💋‍👨🏿	beijo: mulher, homem, pele morena escura e pele escura	amor beijar beijo casal coração homem mulher pele escura pele morena escura pessoas romance
👩🏾‍❤‍💋‍👩🏻	beijo: mulher, mulher, pele morena escura e pele clara	amor beijar beijo casal coração mulher pele clara pele morena escura pessoas romance
👩🏾‍❤‍💋‍👩🏼	beijo: mulher, mulher, pele morena escura e pele morena clara	amor beijar beijo casal coração mulher pele morena clara pele morena escura pessoas romance
👩🏾‍❤‍💋‍👩🏽	beijo: mulher, mulher, pele morena escura e pele morena	amor beijar beijo casal coração mulher pele morena pele morena escura pessoas romance
👩🏾‍❤‍💋‍👩🏾	beijo: mulher, mulher e pele morena escura	amor beijar beijo casal coração mulher pele morena escura pessoas romance
👩🏾‍❤‍💋‍👩🏿	beijo: mulher, mulher, pele morena escura e pele escura	amor beijar beijo casal coração mulher pele escura pele morena escura pessoas romance
👩🏾‍🌾	fazendeira: pele morena escura	agricultora fazendeira jardineira mulher pele morena escura
👩🏾‍🍳	cozinheira: pele morena escura	chef cozinheira mulher pele morena escura
👩🏾‍🍼	mulher alimentando bebê: pele morena escura	alimentando amamentação amamentando amor bebê mãe mamãe mulher nascido neném pele morena escura pessoa recém recém-nascido
👩🏾‍🎓	aluna: pele morena escura	aluna estudante formanda mulher pele morena escura
👩🏾‍🎤	cantora: pele morena escura	artista atriz cantora mulher pele morena escura pop rock
👩🏾‍🎨	artista plástica: pele morena escura	artista artista plástica mulher pele morena escura pintura
👩🏾‍🏫	professora: pele morena escura	instrutora mestra mulher pele morena escura professora
👩🏾‍🏭	operária: pele morena escura	fábrica indústria mulher operária pele morena escura trabalhadora
👩🏾‍🐰‍👩🏻	mulheres com orelhas de coelho: pele morena escura e pele clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele morena escura
👩🏾‍🐰‍👩🏼	mulheres com orelhas de coelho: pele morena escura e pele morena clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena clara pele morena escura
👩🏾‍🐰‍👩🏽	mulheres com orelhas de coelho: pele morena escura e pele morena	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena pele morena escura
👩🏾‍🐰‍👩🏿	mulheres com orelhas de coelho: pele morena escura e pele escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura pele morena escura
👩🏾‍💻	tecnóloga: pele morena escura	codificadora computador criadora desenvolvedora inventora mulher pele morena escura programadora software tecnóloga
👩🏾‍💼	funcionária de escritório: pele morena escura	arquiteta branco colarinho empresária escritório funcionária gerente mulher pele morena escura
👩🏾‍🔧	mecânica: pele morena escura	eletricista encanadora mecânica mulher pele morena escura prestadora de serviços
👩🏾‍🔬	cientista mulher: pele morena escura	bióloga cientista física mulher pele morena escura professora química
👩🏾‍🚀	astronauta mulher: pele morena escura	astronauta espaço foguete mulher pele morena escura
👩🏾‍🚒	bombeira: pele morena escura	bombeira caminhão corpo de bombeiros fogo incêndio mulher pele morena escura
👩🏾‍🤝‍👨🏻	homem e mulher de mãos dadas: pele morena escura e pele clara	amigos casal homem mãos dadas mulher pele clara pele morena escura pessoas
👩🏾‍🤝‍👨🏼	homem e mulher de mãos dadas: pele morena escura e pele morena clara	amigos casal homem mãos dadas mulher pele morena clara pele morena escura pessoas
👩🏾‍🤝‍👨🏽	homem e mulher de mãos dadas: pele morena escura e pele morena	amigos casal homem mãos dadas mulher pele morena pele morena escura pessoas
👩🏾‍🤝‍👨🏿	homem e mulher de mãos dadas: pele morena escura e pele escura	amigos casal homem mãos dadas mulher pele escura pele morena escura pessoas
👩🏾‍🤝‍👩🏻	duas mulheres de mãos dadas: pele morena escura e pele clara	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele morena escura pessoa
👩🏾‍🤝‍👩🏼	duas mulheres de mãos dadas: pele morena escura e pele morena clara	amigas casal dadas gêmeas mãos parceiras parceria pele morena clara pele morena escura pessoa
👩🏾‍🤝‍👩🏽	duas mulheres de mãos dadas: pele morena escura e pele morena	amigas casal dadas gêmeas mãos parceiras parceria pele morena pele morena escura pessoa
👩🏾‍🤝‍👩🏿	duas mulheres de mãos dadas: pele morena escura e pele escura	amigas casal dadas gêmeas mãos parceiras parceria pele escura pele morena escura pessoa
👩🏾‍🦯	mulher com bengala para cego: pele morena escura	accessibilidade cega deficiência visual mulher mulher com bengala para cego pele morena escura
👩🏾‍🦯‍➡	mulher com bengala para cego: pele morena escura e de frente para a direita	a accessibilidade cega de deficiência visual direita frente mulher mulher com bengala para cego para pele morena escura
👩🏾‍🦰	mulher: pele morena escura e cabelo vermelho	adulta cabelo vermelho garota guria loira menina mina mulher pele morena escura
👩🏾‍🦱	mulher: pele morena escura e cabelo cacheado	adulta cabelo cacheado garota guria loira menina mina mulher pele morena escura
👩🏾‍🦲	mulher: pele morena escura e careca	adulta careca garota guria loira menina mina mulher pele morena escura
👩🏾‍🦳	mulher: pele morena escura e cabelo branco	adulta cabelo branco garota guria loira menina mina mulher pele morena escura
👩🏾‍🦼	mulher em cadeira de rodas motorizada: pele morena escura	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas motorizada pele morena escura
👩🏾‍🦼‍➡	mulher em cadeira de rodas motorizada: pele morena escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas motorizada para pele morena escura
👩🏾‍🦽	mulher em cadeira de rodas manual: pele morena escura	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas manual pele morena escura
👩🏾‍🦽‍➡	mulher em cadeira de rodas manual: pele morena escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas manual para pele morena escura
👩🏾‍🫯‍👩🏻	mulheres lutando: pele morena escura e pele clara	combate esporte greco-romana livre luta lutadora mulher pele clara pele morena escura torneio
👩🏾‍🫯‍👩🏼	mulheres lutando: pele morena escura e pele morena clara	combate esporte greco-romana livre luta lutadora mulher pele morena clara pele morena escura torneio
👩🏾‍🫯‍👩🏽	mulheres lutando: pele morena escura e pele morena	combate esporte greco-romana livre luta lutadora mulher pele morena pele morena escura torneio
👩🏾‍🫯‍👩🏿	mulheres lutando: pele morena escura e pele escura	combate esporte greco-romana livre luta lutadora mulher pele escura pele morena escura torneio
👩🏿	mulher: pele escura	adulta garota guria loira menina mina mulher pele escura
👩🏿‍⚕	mulher profissional da saúde: pele escura	doutora enfermeira garota guria médica menina mulher mulher profissional da saúde pele escura saúde terapeuta
👩🏿‍⚖	juíza: pele escura	balança juíza justiça mulher pele escura
👩🏿‍✈	piloto de avião mulher: pele escura	avião garota guria mulher pele escura piloto piloto de avião mulher voando
👩🏿‍❤‍👨🏻	casal apaixonado: mulher, homem, pele escura e pele clara	casal casal apaixonado casal com um coração coração homem mulher pele clara pele escura pessoas romance
👩🏿‍❤‍👨🏼	casal apaixonado: mulher, homem, pele escura e pele morena clara	casal casal apaixonado casal com um coração coração homem mulher pele escura pele morena clara pessoas romance
👩🏿‍❤‍👨🏽	casal apaixonado: mulher, homem, pele escura e pele morena	casal casal apaixonado casal com um coração coração homem mulher pele escura pele morena pessoas romance
👩🏿‍❤‍👨🏾	casal apaixonado: mulher, homem, pele escura e pele morena escura	casal casal apaixonado casal com um coração coração homem mulher pele escura pele morena escura pessoas romance
👩🏿‍❤‍👨🏿	casal apaixonado: mulher, homem e pele escura	casal casal apaixonado casal com um coração coração homem mulher pele escura pessoas romance
👩🏿‍❤‍👩🏻	casal apaixonado: mulher, mulher, pele escura e pele clara	casal casal apaixonado casal com um coração coração mulher pele clara pele escura pessoas romance
👩🏿‍❤‍👩🏼	casal apaixonado: mulher, mulher, pele escura e pele morena clara	casal casal apaixonado casal com um coração coração mulher pele escura pele morena clara pessoas romance
👩🏿‍❤‍👩🏽	casal apaixonado: mulher, mulher, pele escura e pele morena	casal casal apaixonado casal com um coração coração mulher pele escura pele morena pessoas romance
👩🏿‍❤‍👩🏾	casal apaixonado: mulher, mulher, pele escura e pele morena escura	casal casal apaixonado casal com um coração coração mulher pele escura pele morena escura pessoas romance
👩🏿‍❤‍👩🏿	casal apaixonado: mulher, mulher e pele escura	casal casal apaixonado casal com um coração coração mulher pele escura pessoas romance
👩🏿‍❤‍💋‍👨🏻	beijo: mulher, homem, pele escura e pele clara	amor beijar beijo casal coração homem mulher pele clara pele escura pessoas romance
👩🏿‍❤‍💋‍👨🏼	beijo: mulher, homem, pele escura e pele morena clara	amor beijar beijo casal coração homem mulher pele escura pele morena clara pessoas romance
👩🏿‍❤‍💋‍👨🏽	beijo: mulher, homem, pele escura e pele morena	amor beijar beijo casal coração homem mulher pele escura pele morena pessoas romance
👩🏿‍❤‍💋‍👨🏾	beijo: mulher, homem, pele escura e pele morena escura	amor beijar beijo casal coração homem mulher pele escura pele morena escura pessoas romance
👩🏿‍❤‍💋‍👨🏿	beijo: mulher, homem e pele escura	amor beijar beijo casal coração homem mulher pele escura pessoas romance
👩🏿‍❤‍💋‍👩🏻	beijo: mulher, mulher, pele escura e pele clara	amor beijar beijo casal coração mulher pele clara pele escura pessoas romance
👩🏿‍❤‍💋‍👩🏼	beijo: mulher, mulher, pele escura e pele morena clara	amor beijar beijo casal coração mulher pele escura pele morena clara pessoas romance
👩🏿‍❤‍💋‍👩🏽	beijo: mulher, mulher, pele escura e pele morena	amor beijar beijo casal coração mulher pele escura pele morena pessoas romance
👩🏿‍❤‍💋‍👩🏾	beijo: mulher, mulher, pele escura e pele morena escura	amor beijar beijo casal coração mulher pele escura pele morena escura pessoas romance
👩🏿‍❤‍💋‍👩🏿	beijo: mulher, mulher e pele escura	amor beijar beijo casal coração mulher pele escura pessoas romance
👩🏿‍🌾	fazendeira: pele escura	agricultora fazendeira jardineira mulher pele escura
👩🏿‍🍳	cozinheira: pele escura	chef cozinheira mulher pele escura
👩🏿‍🍼	mulher alimentando bebê: pele escura	alimentando amamentação amamentando amor bebê mãe mamãe mulher nascido neném pele escura pessoa recém recém-nascido
👩🏿‍🎓	aluna: pele escura	aluna estudante formanda mulher pele escura
👩🏿‍🎤	cantora: pele escura	artista atriz cantora mulher pele escura pop rock
👩🏿‍🎨	artista plástica: pele escura	artista artista plástica mulher pele escura pintura
👩🏿‍🏫	professora: pele escura	instrutora mestra mulher pele escura professora
👩🏿‍🏭	operária: pele escura	fábrica indústria mulher operária pele escura trabalhadora
👩🏿‍🐰‍👩🏻	mulheres com orelhas de coelho: pele escura e pele clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara pele escura
👩🏿‍🐰‍👩🏼	mulheres com orelhas de coelho: pele escura e pele morena clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura pele morena clara
👩🏿‍🐰‍👩🏽	mulheres com orelhas de coelho: pele escura e pele morena	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura pele morena
👩🏿‍🐰‍👩🏾	mulheres com orelhas de coelho: pele escura e pele morena escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura pele morena escura
👩🏿‍💻	tecnóloga: pele escura	codificadora computador criadora desenvolvedora inventora mulher pele escura programadora software tecnóloga
👩🏿‍💼	funcionária de escritório: pele escura	arquiteta branco colarinho empresária escritório funcionária gerente mulher pele escura
👩🏿‍🔧	mecânica: pele escura	eletricista encanadora mecânica mulher pele escura prestadora de serviços
👩🏿‍🔬	cientista mulher: pele escura	bióloga cientista física mulher pele escura professora química
👩🏿‍🚀	astronauta mulher: pele escura	astronauta espaço foguete mulher pele escura
👩🏿‍🚒	bombeira: pele escura	bombeira caminhão corpo de bombeiros fogo incêndio mulher pele escura
👩🏿‍🤝‍👨🏻	homem e mulher de mãos dadas: pele escura e pele clara	amigos casal homem mãos dadas mulher pele clara pele escura pessoas
👩🏿‍🤝‍👨🏼	homem e mulher de mãos dadas: pele escura e pele morena clara	amigos casal homem mãos dadas mulher pele escura pele morena clara pessoas
👩🏿‍🤝‍👨🏽	homem e mulher de mãos dadas: pele escura e pele morena	amigos casal homem mãos dadas mulher pele escura pele morena pessoas
👩🏿‍🤝‍👨🏾	homem e mulher de mãos dadas: pele escura e pele morena escura	amigos casal homem mãos dadas mulher pele escura pele morena escura pessoas
👩🏿‍🤝‍👩🏻	duas mulheres de mãos dadas: pele escura e pele clara	amigas casal dadas gêmeas mãos parceiras parceria pele clara pele escura pessoa
👩🏿‍🤝‍👩🏼	duas mulheres de mãos dadas: pele escura e pele morena clara	amigas casal dadas gêmeas mãos parceiras parceria pele escura pele morena clara pessoa
👩🏿‍🤝‍👩🏽	duas mulheres de mãos dadas: pele escura e pele morena	amigas casal dadas gêmeas mãos parceiras parceria pele escura pele morena pessoa
👩🏿‍🤝‍👩🏾	duas mulheres de mãos dadas: pele escura e pele morena escura	amigas casal dadas gêmeas mãos parceiras parceria pele escura pele morena escura pessoa
👩🏿‍🦯	mulher com bengala para cego: pele escura	accessibilidade cega deficiência visual mulher mulher com bengala para cego pele escura
👩🏿‍🦯‍➡	mulher com bengala para cego: pele escura e de frente para a direita	a accessibilidade cega de deficiência visual direita frente mulher mulher com bengala para cego para pele escura
👩🏿‍🦰	mulher: pele escura e cabelo vermelho	adulta cabelo vermelho garota guria loira menina mina mulher pele escura
👩🏿‍🦱	mulher: pele escura e cabelo cacheado	adulta cabelo cacheado garota guria loira menina mina mulher pele escura
👩🏿‍🦲	mulher: pele escura e careca	adulta careca garota guria loira menina mina mulher pele escura
👩🏿‍🦳	mulher: pele escura e cabelo branco	adulta cabelo branco garota guria loira menina mina mulher pele escura
👩🏿‍🦼	mulher em cadeira de rodas motorizada: pele escura	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas motorizada pele escura
👩🏿‍🦼‍➡	mulher em cadeira de rodas motorizada: pele escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas motorizada para pele escura
👩🏿‍🦽	mulher em cadeira de rodas manual: pele escura	acessibilidade cadeira de rodas mulher mulher em cadeira de rodas manual pele escura
👩🏿‍🦽‍➡	mulher em cadeira de rodas manual: pele escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente mulher mulher em cadeira de rodas manual para pele escura
👩🏿‍🫯‍👩🏻	mulheres lutando: pele escura e pele clara	combate esporte greco-romana livre luta lutadora mulher pele clara pele escura torneio
👩🏿‍🫯‍👩🏼	mulheres lutando: pele escura e pele morena clara	combate esporte greco-romana livre luta lutadora mulher pele escura pele morena clara torneio
👩🏿‍🫯‍👩🏽	mulheres lutando: pele escura e pele morena	combate esporte greco-romana livre luta lutadora mulher pele escura pele morena torneio
👩🏿‍🫯‍👩🏾	mulheres lutando: pele escura e pele morena escura	combate esporte greco-romana livre luta lutadora mulher pele escura pele morena escura torneio
👪	família	família filho mãe pai pessoas um filho
👫	homem e mulher de mãos dadas	amigos casal homem mãos dadas mulher pessoas
👫🏻	homem e mulher de mãos dadas: pele clara	amigos casal homem mãos dadas mulher pele clara pessoas
👫🏼	homem e mulher de mãos dadas: pele morena clara	amigos casal homem mãos dadas mulher pele morena clara pessoas
👫🏽	homem e mulher de mãos dadas: pele morena	amigos casal homem mãos dadas mulher pele morena pessoas
👫🏾	homem e mulher de mãos dadas: pele morena escura	amigos casal homem mãos dadas mulher pele morena escura pessoas
👫🏿	homem e mulher de mãos dadas: pele escura	amigos casal homem mãos dadas mulher pele escura pessoas
👬	dois homens de mãos dadas	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pessoas
👬🏻	dois homens de mãos dadas: pele clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele clara pessoas
👬🏼	dois homens de mãos dadas: pele morena clara	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena clara pessoas
👬🏽	dois homens de mãos dadas: pele morena	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena pessoas
👬🏾	dois homens de mãos dadas: pele morena escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele morena escura pessoas
👬🏿	dois homens de mãos dadas: pele escura	amigos casal dois homens gêmeos homem irmãos mãos dadas namorados pele escura pessoas
👭	duas mulheres de mãos dadas	amigas casal dadas gêmeas mãos parceiras parceria pessoa
👭🏻	duas mulheres de mãos dadas: pele clara	amigas casal dadas gêmeas mãos parceiras parceria pele clara pessoa
👭🏼	duas mulheres de mãos dadas: pele morena clara	amigas casal dadas gêmeas mãos parceiras parceria pele morena clara pessoa
👭🏽	duas mulheres de mãos dadas: pele morena	amigas casal dadas gêmeas mãos parceiras parceria pele morena pessoa
👭🏾	duas mulheres de mãos dadas: pele morena escura	amigas casal dadas gêmeas mãos parceiras parceria pele morena escura pessoa
👭🏿	duas mulheres de mãos dadas: pele escura	amigas casal dadas gêmeas mãos parceiras parceria pele escura pessoa
👮	policial	autoridade multar pessoa polícia policial prender
👮‍♀	policial mulher	autoridade mulher multar polícia policial prender tira
👮‍♂	policial homem	homem polícia policial tira
👮🏻	policial: pele clara	autoridade multar pele clara pessoa polícia policial prender
👮🏻‍♀	policial mulher: pele clara	autoridade mulher multar pele clara polícia policial prender tira
👮🏻‍♂	policial homem: pele clara	homem pele clara polícia policial tira
👮🏼	policial: pele morena clara	autoridade multar pele morena clara pessoa polícia policial prender
👮🏼‍♀	policial mulher: pele morena clara	autoridade mulher multar pele morena clara polícia policial prender tira
👮🏼‍♂	policial homem: pele morena clara	homem pele morena clara polícia policial tira
👮🏽	policial: pele morena	autoridade multar pele morena pessoa polícia policial prender
👮🏽‍♀	policial mulher: pele morena	autoridade mulher multar pele morena polícia policial prender tira
👮🏽‍♂	policial homem: pele morena	homem pele morena polícia policial tira
👮🏾	policial: pele morena escura	autoridade multar pele morena escura pessoa polícia policial prender
👮🏾‍♀	policial mulher: pele morena escura	autoridade mulher multar pele morena escura polícia policial prender tira
👮🏾‍♂	policial homem: pele morena escura	homem pele morena escura polícia policial tira
👮🏿	policial: pele escura	autoridade multar pele escura pessoa polícia policial prender
👮🏿‍♀	policial mulher: pele escura	autoridade mulher multar pele escura polícia policial prender tira
👮🏿‍♂	policial homem: pele escura	homem pele escura polícia policial tira
👯	pessoas com orelhas de coelho	amigas coelho dançar dançarinas festa gêmeas melhores orelhas
👯‍♀	mulheres com orelhas de coelho	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho
👯‍♂	homens com orelhas de coelho	coelho dançarino festa homem meninos orelhas
👯🏻	pessoas com orelhas de coelho: pele clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara
👯🏻‍♀	mulheres com orelhas de coelho: pele clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele clara
👯🏻‍♂	homens com orelhas de coelho: pele clara	coelho dançarino festa homem meninos orelhas pele clara
👯🏼	pessoas com orelhas de coelho: pele morena clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena clara
👯🏼‍♀	mulheres com orelhas de coelho: pele morena clara	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena clara
👯🏼‍♂	homens com orelhas de coelho: pele morena clara	coelho dançarino festa homem meninos orelhas pele morena clara
👯🏽	pessoas com orelhas de coelho: pele morena	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena
👯🏽‍♀	mulheres com orelhas de coelho: pele morena	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena
👯🏽‍♂	homens com orelhas de coelho: pele morena	coelho dançarino festa homem meninos orelhas pele morena
👯🏾	pessoas com orelhas de coelho: pele morena escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena escura
👯🏾‍♀	mulheres com orelhas de coelho: pele morena escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele morena escura
👯🏾‍♂	homens com orelhas de coelho: pele morena escura	coelho dançarino festa homem meninos orelhas pele morena escura
👯🏿	pessoas com orelhas de coelho: pele escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura
👯🏿‍♀	mulheres com orelhas de coelho: pele escura	dançarinas festa mulheres mulheres com orelhas de coelho orelha de coelho pele escura
👯🏿‍♂	homens com orelhas de coelho: pele escura	coelho dançarino festa homem meninos orelhas pele escura
👰	pessoa com véu	casamento noiva noiva com véu pessoa com véu pessoas véu véu de noiva
👰‍♀	noiva com véu	noiva noiva com véu véu
👰‍♂	noivo com véu	noivo noivo com véu véu
👰🏻	pessoa com véu: pele clara	casamento noiva noiva com véu pele clara pessoa com véu pessoas véu véu de noiva
👰🏻‍♀	noiva com véu: pele clara	noiva noiva com véu pele clara véu
👰🏻‍♂	noivo com véu: pele clara	noivo noivo com véu pele clara véu
👰🏼	pessoa com véu: pele morena clara	casamento noiva noiva com véu pele morena clara pessoa com véu pessoas véu véu de noiva
👰🏼‍♀	noiva com véu: pele morena clara	noiva noiva com véu pele morena clara véu
👰🏼‍♂	noivo com véu: pele morena clara	noivo noivo com véu pele morena clara véu
👰🏽	pessoa com véu: pele morena	casamento noiva noiva com véu pele morena pessoa com véu pessoas véu véu de noiva
👰🏽‍♀	noiva com véu: pele morena	noiva noiva com véu pele morena véu
👰🏽‍♂	noivo com véu: pele morena	noivo noivo com véu pele morena véu
👰🏾	pessoa com véu: pele morena escura	casamento noiva noiva com véu pele morena escura pessoa com véu pessoas véu véu de noiva
👰🏾‍♀	noiva com véu: pele morena escura	noiva noiva com véu pele morena escura véu
👰🏾‍♂	noivo com véu: pele morena escura	noivo noivo com véu pele morena escura véu
👰🏿	pessoa com véu: pele escura	casamento noiva noiva com véu pele escura pessoa com véu pessoas véu véu de noiva
👰🏿‍♀	noiva com véu: pele escura	noiva noiva com véu pele escura véu
👰🏿‍♂	noivo com véu: pele escura	noivo noivo com véu pele escura véu
👱	pessoa: cabelo louro	cabelo loiro louro pessoa pessoa loira pessoa loura pessoa: cabelo louro rosto
👱‍♀	mulher: cabelo loiro	garota guria loira loura menina mulher mulher: cabelo loiro
👱‍♂	homem: cabelo loiro	cabelo homem homem: cabelo loiro loiro louro
👱🏻	pessoa: pele clara e cabelo louro	cabelo loiro louro pele clara pessoa pessoa loira pessoa loura pessoa: cabelo louro rosto
👱🏻‍♀	mulher: pele clara e cabelo loiro	cabelo loiro garota guria loira loura menina mulher mulher: cabelo loiro pele clara
👱🏻‍♂	homem: pele clara e cabelo loiro	cabelo homem homem: cabelo loiro loiro louro pele clara
👱🏼	pessoa: pele morena clara e cabelo louro	cabelo loiro louro pele morena clara pessoa pessoa loira pessoa loura pessoa: cabelo louro rosto
👱🏼‍♀	mulher: pele morena clara e cabelo loiro	cabelo loiro garota guria loira loura menina mulher mulher: cabelo loiro pele morena clara
👱🏼‍♂	homem: pele morena clara e cabelo loiro	cabelo homem homem: cabelo loiro loiro louro pele morena clara
👱🏽	pessoa: pele morena e cabelo louro	cabelo loiro louro pele morena pessoa pessoa loira pessoa loura pessoa: cabelo louro rosto
👱🏽‍♀	mulher: pele morena e cabelo loiro	cabelo loiro garota guria loira loura menina mulher mulher: cabelo loiro pele morena
👱🏽‍♂	homem: pele morena e cabelo loiro	cabelo homem homem: cabelo loiro loiro louro pele morena
👱🏾	pessoa: pele morena escura e cabelo louro	cabelo loiro louro pele morena escura pessoa pessoa loira pessoa loura pessoa: cabelo louro rosto
👱🏾‍♀	mulher: pele morena escura e cabelo loiro	cabelo loiro garota guria loira loura menina mulher mulher: cabelo loiro pele morena escura
👱🏾‍♂	homem: pele morena escura e cabelo loiro	cabelo homem homem: cabelo loiro loiro louro pele morena escura
👱🏿	pessoa: pele escura e cabelo louro	cabelo loiro louro pele escura pessoa pessoa loira pessoa loura pessoa: cabelo louro rosto
👱🏿‍♀	mulher: pele escura e cabelo loiro	cabelo loiro garota guria loira loura menina mulher mulher: cabelo loiro pele escura
👱🏿‍♂	homem: pele escura e cabelo loiro	cabelo homem homem: cabelo loiro loiro louro pele escura
👲	homem de boné	chapéu chinês gua pi mao guapimao homem com gua pi mao homem de boné pessoas
👲🏻	homem de boné: pele clara	chapéu chinês gua pi mao guapimao homem com gua pi mao homem de boné pele clara pessoas
👲🏼	homem de boné: pele morena clara	chapéu chinês gua pi mao guapimao homem com gua pi mao homem de boné pele morena clara pessoas
👲🏽	homem de boné: pele morena	chapéu chinês gua pi mao guapimao homem com gua pi mao homem de boné pele morena pessoas
👲🏾	homem de boné: pele morena escura	chapéu chinês gua pi mao guapimao homem com gua pi mao homem de boné pele morena escura pessoas
👲🏿	homem de boné: pele escura	chapéu chinês gua pi mao guapimao homem com gua pi mao homem de boné pele escura pessoas
👳	pessoa com turbante	pessoa pessoa com turbante turbante
👳‍♀	mulher com turbante	mulher mulher com turbante turbante
👳‍♂	homem com turbante	homem homem com turbante turbante
👳🏻	pessoa com turbante: pele clara	pele clara pessoa pessoa com turbante turbante
👳🏻‍♀	mulher com turbante: pele clara	mulher mulher com turbante pele clara turbante
👳🏻‍♂	homem com turbante: pele clara	homem homem com turbante pele clara turbante
👳🏼	pessoa com turbante: pele morena clara	pele morena clara pessoa pessoa com turbante turbante
👳🏼‍♀	mulher com turbante: pele morena clara	mulher mulher com turbante pele morena clara turbante
👳🏼‍♂	homem com turbante: pele morena clara	homem homem com turbante pele morena clara turbante
👳🏽	pessoa com turbante: pele morena	pele morena pessoa pessoa com turbante turbante
👳🏽‍♀	mulher com turbante: pele morena	mulher mulher com turbante pele morena turbante
👳🏽‍♂	homem com turbante: pele morena	homem homem com turbante pele morena turbante
👳🏾	pessoa com turbante: pele morena escura	pele morena escura pessoa pessoa com turbante turbante
👳🏾‍♀	mulher com turbante: pele morena escura	mulher mulher com turbante pele morena escura turbante
👳🏾‍♂	homem com turbante: pele morena escura	homem homem com turbante pele morena escura turbante
👳🏿	pessoa com turbante: pele escura	pele escura pessoa pessoa com turbante turbante
👳🏿‍♀	mulher com turbante: pele escura	mulher mulher com turbante pele escura turbante
👳🏿‍♂	homem com turbante: pele escura	homem homem com turbante pele escura turbante
👴	homem idoso	adulto avô careca homem idoso pessoas vovô
👴🏻	homem idoso: pele clara	adulto avô careca homem idoso pele clara pessoas vovô
👴🏼	homem idoso: pele morena clara	adulto avô careca homem idoso pele morena clara pessoas vovô
👴🏽	homem idoso: pele morena	adulto avô careca homem idoso pele morena pessoas vovô
👴🏾	homem idoso: pele morena escura	adulto avô careca homem idoso pele morena escura pessoas vovô
👴🏿	homem idoso: pele escura	adulto avô careca homem idoso pele escura pessoas vovô
👵	idosa	adulta idosa mulher pessoas velhinha vovó vovozinha
👵🏻	idosa: pele clara	adulta idosa mulher pele clara pessoas velhinha vovó vovozinha
👵🏼	idosa: pele morena clara	adulta idosa mulher pele morena clara pessoas velhinha vovó vovozinha
👵🏽	idosa: pele morena	adulta idosa mulher pele morena pessoas velhinha vovó vovozinha
👵🏾	idosa: pele morena escura	adulta idosa mulher pele morena escura pessoas velhinha vovó vovozinha
👵🏿	idosa: pele escura	adulta idosa mulher pele escura pessoas velhinha vovó vovozinha
👶	bebê	bebê bebezinho grávida neném pessoas recém-nascido
👶🏻	bebê: pele clara	bebê bebezinho grávida neném pele clara pessoas recém-nascido
👶🏼	bebê: pele morena clara	bebê bebezinho grávida neném pele morena clara pessoas recém-nascido
👶🏽	bebê: pele morena	bebê bebezinho grávida neném pele morena pessoas recém-nascido
👶🏾	bebê: pele morena escura	bebê bebezinho grávida neném pele morena escura pessoas recém-nascido
👶🏿	bebê: pele escura	bebê bebezinho grávida neném pele escura pessoas recém-nascido
👷	trabalhador de construção civil	capacete chapéu construção construção civil construir pessoa trabalhador trabalhador de construção civil
👷‍♀	pedreira	capacete construção contrução mulher operária operário pedreira pedreiro
👷‍♂	pedreiro	construção homem operário pedreiro
👷🏻	trabalhador de construção civil: pele clara	capacete chapéu construção construção civil construir pele clara pessoa trabalhador trabalhador de construção civil
👷🏻‍♀	pedreira: pele clara	capacete construção contrução mulher operária operário pedreira pedreiro pele clara
👷🏻‍♂	pedreiro: pele clara	construção homem operário pedreiro pele clara
👷🏼	trabalhador de construção civil: pele morena clara	capacete chapéu construção construção civil construir pele morena clara pessoa trabalhador trabalhador de construção civil
👷🏼‍♀	pedreira: pele morena clara	capacete construção contrução mulher operária operário pedreira pedreiro pele morena clara
👷🏼‍♂	pedreiro: pele morena clara	construção homem operário pedreiro pele morena clara
👷🏽	trabalhador de construção civil: pele morena	capacete chapéu construção construção civil construir pele morena pessoa trabalhador trabalhador de construção civil
👷🏽‍♀	pedreira: pele morena	capacete construção contrução mulher operária operário pedreira pedreiro pele morena
👷🏽‍♂	pedreiro: pele morena	construção homem operário pedreiro pele morena
👷🏾	trabalhador de construção civil: pele morena escura	capacete chapéu construção construção civil construir pele morena escura pessoa trabalhador trabalhador de construção civil
👷🏾‍♀	pedreira: pele morena escura	capacete construção contrução mulher operária operário pedreira pedreiro pele morena escura
👷🏾‍♂	pedreiro: pele morena escura	construção homem operário pedreiro pele morena escura
👷🏿	trabalhador de construção civil: pele escura	capacete chapéu construção construção civil construir pele escura pessoa trabalhador trabalhador de construção civil
👷🏿‍♀	pedreira: pele escura	capacete construção contrução mulher operária operário pedreira pedreiro pele escura
👷🏿‍♂	pedreiro: pele escura	construção homem operário pedreiro pele escura
👸	princesa	conto coroa fadas fantasia loira menina mulher pessoas princesa rainha
👸🏻	princesa: pele clara	conto coroa fadas fantasia loira menina mulher pele clara pessoas princesa rainha
👸🏼	princesa: pele morena clara	conto coroa fadas fantasia loira menina mulher pele morena clara pessoas princesa rainha
👸🏽	princesa: pele morena	conto coroa fadas fantasia loira menina mulher pele morena pessoas princesa rainha
👸🏾	princesa: pele morena escura	conto coroa fadas fantasia loira menina mulher pele morena escura pessoas princesa rainha
👸🏿	princesa: pele escura	conto coroa fadas fantasia loira menina mulher pele escura pessoas princesa rainha
👹	ogro	assustador conto de fadas demoníaco japonês malvado máscara monstro ogro oni rosto
👺	duende japonês	bravo conto duende fadas goblin japonês máscara monstro raiva rosto tengu zangado
👻	fantasma	assombração assombrado buu conto fadas fantasma halloween rosto
👼	bebê anjo	anjo bebê conto fadas rosto
👼🏻	bebê anjo: pele clara	anjo bebê conto fadas pele clara rosto
👼🏼	bebê anjo: pele morena clara	anjo bebê conto fadas pele morena clara rosto
👼🏽	bebê anjo: pele morena	anjo bebê conto fadas pele morena rosto
👼🏾	bebê anjo: pele morena escura	anjo bebê conto fadas pele morena escura rosto
👼🏿	bebê anjo: pele escura	anjo bebê conto fadas pele escura rosto
👽	alienígena	alienígena extraterrestre OVNI rosto
👾	monstro alienígena	alien E.T. extraterrestre game invasores monstro OVNI pixelado
👿	rosto zangado com chifres	bravo chifres demônio diabinho diabo rosto zangado
💀	caveira	caveira conto corpo fadas morte rosto
💁	pessoa com a palma virada para cima	ajuda diva divo fala sério fofoca informações jogada de cabelo mão pessoa pessoa com a mão virada para cima pessoa com a palma virada para cima sarcasmo
💁‍♀	mulher com a palma virada para cima	mulher mulher com a palma virada para cima
💁‍♂	homem com a palma virada para cima	ajuda fofoca garoto gorjeta guri homem homem com a palma virada para cima menino sarcasmo sarcástico
💁🏻	pessoa com a palma virada para cima: pele clara	ajuda diva divo fala sério fofoca informações jogada de cabelo mão pele clara pessoa pessoa com a mão virada para cima pessoa com a palma virada para cima sarcasmo
💁🏻‍♀	mulher com a palma virada para cima: pele clara	mulher mulher com a palma virada para cima pele clara
💁🏻‍♂	homem com a palma virada para cima: pele clara	ajuda fofoca garoto gorjeta guri homem homem com a palma virada para cima menino pele clara sarcasmo sarcástico
💁🏼	pessoa com a palma virada para cima: pele morena clara	ajuda diva divo fala sério fofoca informações jogada de cabelo mão pele morena clara pessoa pessoa com a mão virada para cima pessoa com a palma virada para cima sarcasmo
💁🏼‍♀	mulher com a palma virada para cima: pele morena clara	mulher mulher com a palma virada para cima pele morena clara
💁🏼‍♂	homem com a palma virada para cima: pele morena clara	ajuda fofoca garoto gorjeta guri homem homem com a palma virada para cima menino pele morena clara sarcasmo sarcástico
💁🏽	pessoa com a palma virada para cima: pele morena	ajuda diva divo fala sério fofoca informações jogada de cabelo mão pele morena pessoa pessoa com a mão virada para cima pessoa com a palma virada para cima sarcasmo
💁🏽‍♀	mulher com a palma virada para cima: pele morena	mulher mulher com a palma virada para cima pele morena
💁🏽‍♂	homem com a palma virada para cima: pele morena	ajuda fofoca garoto gorjeta guri homem homem com a palma virada para cima menino pele morena sarcasmo sarcástico
💁🏾	pessoa com a palma virada para cima: pele morena escura	ajuda diva divo fala sério fofoca informações jogada de cabelo mão pele morena escura pessoa pessoa com a mão virada para cima pessoa com a palma virada para cima sarcasmo
💁🏾‍♀	mulher com a palma virada para cima: pele morena escura	mulher mulher com a palma virada para cima pele morena escura
💁🏾‍♂	homem com a palma virada para cima: pele morena escura	ajuda fofoca garoto gorjeta guri homem homem com a palma virada para cima menino pele morena escura sarcasmo sarcástico
💁🏿	pessoa com a palma virada para cima: pele escura	ajuda diva divo fala sério fofoca informações jogada de cabelo mão pele escura pessoa pessoa com a mão virada para cima pessoa com a palma virada para cima sarcasmo
💁🏿‍♀	mulher com a palma virada para cima: pele escura	mulher mulher com a palma virada para cima pele escura
💁🏿‍♂	homem com a palma virada para cima: pele escura	ajuda fofoca garoto gorjeta guri homem homem com a palma virada para cima menino pele escura sarcasmo sarcástico
💂	guarda	guarda londres palácio pessoas segurança
💂‍♀	guarda mulher	buckingham guarda Londres mulher palacio realeza segurança
💂‍♂	guarda homem	guarda homem segurança
💂🏻	guarda: pele clara	guarda londres palácio pele clara pessoas segurança
💂🏻‍♀	guarda mulher: pele clara	buckingham guarda Londres mulher palacio pele clara realeza segurança
💂🏻‍♂	guarda homem: pele clara	guarda homem pele clara segurança
💂🏼	guarda: pele morena clara	guarda londres palácio pele morena clara pessoas segurança
💂🏼‍♀	guarda mulher: pele morena clara	buckingham guarda Londres mulher palacio pele morena clara realeza segurança
💂🏼‍♂	guarda homem: pele morena clara	guarda homem pele morena clara segurança
💂🏽	guarda: pele morena	guarda londres palácio pele morena pessoas segurança
💂🏽‍♀	guarda mulher: pele morena	buckingham guarda Londres mulher palacio pele morena realeza segurança
💂🏽‍♂	guarda homem: pele morena	guarda homem pele morena segurança
💂🏾	guarda: pele morena escura	guarda londres palácio pele morena escura pessoas segurança
💂🏾‍♀	guarda mulher: pele morena escura	buckingham guarda Londres mulher palacio pele morena escura realeza segurança
💂🏾‍♂	guarda homem: pele morena escura	guarda homem pele morena escura segurança
💂🏿	guarda: pele escura	guarda londres palácio pele escura pessoas segurança
💂🏿‍♀	guarda mulher: pele escura	buckingham guarda Londres mulher palacio pele escura realeza segurança
💂🏿‍♂	guarda homem: pele escura	guarda homem pele escura segurança
💃	mulher dançando	bailarina dança dançando flamenco mulher pessoas salsa tango vamos dançar
💃🏻	mulher dançando: pele clara	bailarina dança dançando flamenco mulher pele clara pessoas salsa tango vamos dançar
💃🏼	mulher dançando: pele morena clara	bailarina dança dançando flamenco mulher pele morena clara pessoas salsa tango vamos dançar
💃🏽	mulher dançando: pele morena	bailarina dança dançando flamenco mulher pele morena pessoas salsa tango vamos dançar
💃🏾	mulher dançando: pele morena escura	bailarina dança dançando flamenco mulher pele morena escura pessoas salsa tango vamos dançar
💃🏿	mulher dançando: pele escura	bailarina dança dançando flamenco mulher pele escura pessoas salsa tango vamos dançar
💄	batom	batom cosméticos makeup maquiagem vermelho
💅	esmalte de unha	cosméticos esmalte esmalte de unha manicure mão unhas
💅🏻	esmalte de unha: pele clara	cosméticos esmalte esmalte de unha manicure mão pele clara unhas
💅🏼	esmalte de unha: pele morena clara	cosméticos esmalte esmalte de unha manicure mão pele morena clara unhas
💅🏽	esmalte de unha: pele morena	cosméticos esmalte esmalte de unha manicure mão pele morena unhas
💅🏾	esmalte de unha: pele morena escura	cosméticos esmalte esmalte de unha manicure mão pele morena escura unhas
💅🏿	esmalte de unha: pele escura	cosméticos esmalte esmalte de unha manicure mão pele escura unhas
💆	pessoa recebendo massagem facial	dor de cabeça massagem massagem facial pele pessoa recebendo massagem facial relaxar rosto spa tensão
💆‍♀	mulher recebendo massagem facial	massagem mulher mulher recebendo massagem facial relaxamento
💆‍♂	homem recebendo massagem facial	acalmar dor de cabeça homem homem recebendo massagem facial massagem menino relaxamento relaxar rosto salão tensão tenso
💆🏻	pessoa recebendo massagem facial: pele clara	dor de cabeça massagem massagem facial pele pele clara pessoa recebendo massagem facial relaxar rosto spa tensão
💆🏻‍♀	mulher recebendo massagem facial: pele clara	massagem mulher mulher recebendo massagem facial pele clara relaxamento
💆🏻‍♂	homem recebendo massagem facial: pele clara	acalmar dor de cabeça homem homem recebendo massagem facial massagem menino pele clara relaxamento relaxar rosto salão tensão tenso
💆🏼	pessoa recebendo massagem facial: pele morena clara	dor de cabeça massagem massagem facial pele pele morena clara pessoa recebendo massagem facial relaxar rosto spa tensão
💆🏼‍♀	mulher recebendo massagem facial: pele morena clara	massagem mulher mulher recebendo massagem facial pele morena clara relaxamento
💆🏼‍♂	homem recebendo massagem facial: pele morena clara	acalmar dor de cabeça homem homem recebendo massagem facial massagem menino pele morena clara relaxamento relaxar rosto salão tensão tenso
💆🏽	pessoa recebendo massagem facial: pele morena	dor de cabeça massagem massagem facial pele pele morena pessoa recebendo massagem facial relaxar rosto spa tensão
💆🏽‍♀	mulher recebendo massagem facial: pele morena	massagem mulher mulher recebendo massagem facial pele morena relaxamento
💆🏽‍♂	homem recebendo massagem facial: pele morena	acalmar dor de cabeça homem homem recebendo massagem facial massagem menino pele morena relaxamento relaxar rosto salão tensão tenso
💆🏾	pessoa recebendo massagem facial: pele morena escura	dor de cabeça massagem massagem facial pele pele morena escura pessoa recebendo massagem facial relaxar rosto spa tensão
💆🏾‍♀	mulher recebendo massagem facial: pele morena escura	massagem mulher mulher recebendo massagem facial pele morena escura relaxamento
💆🏾‍♂	homem recebendo massagem facial: pele morena escura	acalmar dor de cabeça homem homem recebendo massagem facial massagem menino pele morena escura relaxamento relaxar rosto salão tensão tenso
💆🏿	pessoa recebendo massagem facial: pele escura	dor de cabeça massagem massagem facial pele pele escura pessoa recebendo massagem facial relaxar rosto spa tensão
💆🏿‍♀	mulher recebendo massagem facial: pele escura	massagem mulher mulher recebendo massagem facial pele escura relaxamento
💆🏿‍♂	homem recebendo massagem facial: pele escura	acalmar dor de cabeça homem homem recebendo massagem facial massagem menino pele escura relaxamento relaxar rosto salão tensão tenso
💇	pessoa cortando o cabelo	beleza cortando o cabelo corte de cabelo pessoa pessoa cortando o cabelo salão salão de beleza
💇‍♀	mulher cortando o cabelo	corte de cabelo mulher mulher cortando o cabelo salão de beleza
💇‍♂	homem cortando o cabelo	barbeiro beleza cabelo corte homem menino salão
💇🏻	pessoa cortando o cabelo: pele clara	beleza cortando o cabelo corte de cabelo pele clara pessoa pessoa cortando o cabelo salão salão de beleza
💇🏻‍♀	mulher cortando o cabelo: pele clara	corte de cabelo mulher mulher cortando o cabelo pele clara salão de beleza
💇🏻‍♂	homem cortando o cabelo: pele clara	barbeiro beleza cabelo corte homem menino pele clara salão
💇🏼	pessoa cortando o cabelo: pele morena clara	beleza cortando o cabelo corte de cabelo pele morena clara pessoa pessoa cortando o cabelo salão salão de beleza
💇🏼‍♀	mulher cortando o cabelo: pele morena clara	corte de cabelo mulher mulher cortando o cabelo pele morena clara salão de beleza
💇🏼‍♂	homem cortando o cabelo: pele morena clara	barbeiro beleza cabelo corte homem menino pele morena clara salão
💇🏽	pessoa cortando o cabelo: pele morena	beleza cortando o cabelo corte de cabelo pele morena pessoa pessoa cortando o cabelo salão salão de beleza
💇🏽‍♀	mulher cortando o cabelo: pele morena	corte de cabelo mulher mulher cortando o cabelo pele morena salão de beleza
💇🏽‍♂	homem cortando o cabelo: pele morena	barbeiro beleza cabelo corte homem menino pele morena salão
💇🏾	pessoa cortando o cabelo: pele morena escura	beleza cortando o cabelo corte de cabelo pele morena escura pessoa pessoa cortando o cabelo salão salão de beleza
💇🏾‍♀	mulher cortando o cabelo: pele morena escura	corte de cabelo mulher mulher cortando o cabelo pele morena escura salão de beleza
💇🏾‍♂	homem cortando o cabelo: pele morena escura	barbeiro beleza cabelo corte homem menino pele morena escura salão
💇🏿	pessoa cortando o cabelo: pele escura	beleza cortando o cabelo corte de cabelo pele escura pessoa pessoa cortando o cabelo salão salão de beleza
💇🏿‍♀	mulher cortando o cabelo: pele escura	corte de cabelo mulher mulher cortando o cabelo pele escura salão de beleza
💇🏿‍♂	homem cortando o cabelo: pele escura	barbeiro beleza cabelo corte homem menino pele escura salão
💈	barbearia	barbearia barbeiro barber pole cortar cabelo poste poste de barbeiro
💉	seringa	agulha injeção médico remédio seringa vacina vacinação
💊	comprimido	cápsula comprimido medicina médico pílula remédio
💋	marca de beijo	beijo lábios marca de beijo romance
💌	carta de amor	carta carta de amor coração correspondência com coração romance
💍	anel	anel diamante romance
💎	pedra preciosa	diamante joia pedra preciosa
💏	beijo	amor beijar beijo casal coração pessoas romance
💏🏻	beijo: pele clara	amor beijar beijo casal coração pele clara pessoas romance
💏🏼	beijo: pele morena clara	amor beijar beijo casal coração pele morena clara pessoas romance
💏🏽	beijo: pele morena	amor beijar beijo casal coração pele morena pessoas romance
💏🏾	beijo: pele morena escura	amor beijar beijo casal coração pele morena escura pessoas romance
💏🏿	beijo: pele escura	amor beijar beijo casal coração pele escura pessoas romance
💐	buquê	aniversário buquê flor planta romance
💑	casal apaixonado	casal casal apaixonado casal com um coração coração pessoas romance
💑🏻	casal apaixonado: pele clara	casal casal apaixonado casal com um coração coração pele clara pessoas romance
💑🏼	casal apaixonado: pele morena clara	casal casal apaixonado casal com um coração coração pele morena clara pessoas romance
💑🏽	casal apaixonado: pele morena	casal casal apaixonado casal com um coração coração pele morena pessoas romance
💑🏾	casal apaixonado: pele morena escura	casal casal apaixonado casal com um coração coração pele morena escura pessoas romance
💑🏿	casal apaixonado: pele escura	casal casal apaixonado casal com um coração coração pele escura pessoas romance
💒	capela de casamento	capela capela de casamento casamento romance
💓	coração pulsante	amor batendo coração emoção pulsante s2
💔	coração partido	amorosa coração decepção desilusão emoção partido quebrado rompimento s2 sofrendo sofrimento triste
💕	dois corações	amor aniversário casal coração dois emoção s2
💖	coração brilhante	amor brilhante coração emoção emocionante s2
💗	coração crescendo	amor animado batendo coração crescendo emoção nervosismo s2
💘	coração com flecha	amor coração cupido emoção flecha flechado paixão romance s2
💙	coração azul	azul coração emoção s2
💚	coração verde	coração emoção s2 verde
💛	coração amarelo	amarelo amor coração emoção love s2
💜	coração roxo	coração coração lilás emoção roxo s2
💝	coração com fita	amor aniversário coração dia dos namorados fita presente s2
💞	corações girando	adorável amor bonitinho coração corações emoção girando s2
💟	coração decorativo	amor coração decoração decorativo roxo s2 selo
💠	diamante com um ponto	cômico dentro diamante diamante com ponto diamante com um ponto formato de diamante geométrico
💡	lâmpada	elétrica ideia lâmpada luz quadrinhos tenho uma ideia
💢	símbolo de raiva	com raiva emoção engraçado raiva símbolo de raiva
💣	bomba	bomba emoção engraçado explosão explosivo perigo
💤	zzz	boa noite cansada cansado com sono dormindo dormir emoção engraçado roncando sono Zzz
💥	colisão	colisão emoção engraçado explosão símbolo de colisão
💦	pingos de suor	borrifo com suor emoção engraçado pingos de suor splash suor
💧	gota	com suor engraçado gota gota de suor suor
💨	rapidez	correr corrida emoção engraçado fugir rapidez
💩	cocô	cocô estrume excremento fezes pilha
💪	bíceps	academia bíceps contraído engraçado forte musculação músculo
💪🏻	bíceps: pele clara	academia bíceps contraído engraçado forte musculação músculo pele clara
💪🏼	bíceps: pele morena clara	academia bíceps contraído engraçado forte musculação músculo pele morena clara
💪🏽	bíceps: pele morena	academia bíceps contraído engraçado forte musculação músculo pele morena
💪🏾	bíceps: pele morena escura	academia bíceps contraído engraçado forte musculação músculo pele morena escura
💪🏿	bíceps: pele escura	academia bíceps contraído engraçado forte musculação músculo pele escura
💫	zonzo	brilhante emoção engraçado estrelas olhando para as estrelas zonzo
💬	balão de diálogo	balão balão de conversa balão de diálogo diálogo engraçado
💭	balão de pensamento	balão balão de pensamento engraçado ideia invenção inventando pensamento pensando
💮	flor branca	carimbo carimbo de flor carimbo de parabéns flor flor branca
💯	cem pontos	100 cem certamente certeza conte comigo pontos sem dúvida top total
💰	saco de dinheiro	dinheiro dólares saco
💱	câmbio de moeda	banco câmbio câmbio de moeda dinheiro moeda
💲	cifrão	cifrão dinheiro dólar grana moeda símbolo do dólar símbolo do dólar em negrito
💳	cartão de crédito	banco cartão crédito débito dinheiro
💴	nota de iene	cédula dinheiro grana iene moeda nota
💵	nota de dólar	dinheiro dólar moeda nota nota bancária nota de dólar
💶	nota de euro	cédula dinheiro euro grana moeda nota
💷	nota de libra	cédula dinheiro grana libra moeda nota
💸	dinheiro voando	asas banco cédula dinheiro dinheiro indo embora nota voando
💹	gráfico subindo com iene	ascendente ascensão crescimento dinheiro gráfico gráfico subindo com iene iene iene em alta mercado
💺	assento	assento cadeira poltrona
💻	laptop	computador laptop notebook PC pessoal trabalho
💼	maleta	mala maleta pasta
💽	minidisc	computação disc disco HD MD mini minidisc rígido
💾	disquete	computador disco disco flexível disquete
💿	cd	blu-ray cd CD computador disco DVD óptico
📀	DVD	blu-ray cd computador disco dvd DVD óptico
📁	pasta de arquivos	arquivo pasta pasta de arquivos
📂	pasta de arquivos aberta	aberta abrir arquivo pasta
📃	página dobrada	dobrado documento página papel
📄	página voltada para cima	documento oficial página papel
📅	calendário	calendário data datas
📆	calendário com folhas destacáveis	calendário data destacáveis destacável dia folha páginas várias
📇	índice de cartões	índice índice de cartões
📈	gráfico subindo	crescimento diagrama gráfico gráfico de tendência de crescimento gráfico subindo tendência de crescimento
📉	gráfico caindo	diagrama gráfico gráfico caindo gráfico de tendência negativa negativa tendência negativa
📊	gráfico de barras	barra diagrama gráfico
📋	prancheta	anotações prancheta
📌	tacha	alfinete tacha
📍	tacha redonda	alfinete localização mapa redonda tacha
📎	clipe de papel	clipe clipe de papel
📏	régua reta	régua régua reta
📐	régua triangular	ângulo geometria matemática régua triangular triângulo
📑	marcadores de página	marcador marcar página
📒	livro contábil	caderno livro contábil
📓	caderno	caderno folhas
📔	caderno decorado	agenda caderno capa decoração escola livro
📕	livro fechado	apostila fechado livro
📖	livro aberto	aberto biblioteca leitura lendo ler livraria livro
📗	livro verde	biblioteca caderno colégio escola estudar lendo ler livraria livro verde
📘	livro azul	apostila azul escola estudo leitura livro
📙	livro laranja	apostila cartilha laranja livro
📚	livros	biblioteca estudando estudar leitura lendo ler livraria livro livros
📛	crachá	crachá identificação nome
📜	pergaminho	pergaminho rolo de papel
📝	memorando	anotações caderno comunicação lápis memorando notas
📞	telefone	aparelho de telefone comunicação telefone
📟	pager	comunicação pager
📠	fax	comunicação fax máquina de fax
📡	antena parabólica	antena comunicação parabólica satélite
📢	buzina	alto alto-falante aviso buzina comunicado discurso gritar megafone
📣	megafone	aplausos comunicação megafone
📤	bandeja de saída	bandeja caixa comunicação correspondência enviada saída
📥	bandeja de entrada	bandeja caixa comunicação correspondência e-mail email entrada recebida recebido
📦	pacote	caixa embrulho pacote
📧	e-mail	carta comunicação correspondência e-mail
📨	envelope chegando	carta chegando comunicação correspondência e-mail envelope nova recebida
📩	envelope com seta	carta comunicação correspondência e-mail email envelope seta
📪	caixa de correio fechada com bandeira abaixada	abaixada bandeira caixa correio correspondência fechada vazia
📫	caixa de correio fechada com bandeira levantada	bandeira caixa correio correspondência fechada levantada
📬	caixa de correio aberta com bandeira levantada	aberta bandeira caixa de correio aberta com bandeira levantada caixa de correspondência aberta com bandeira levantada correspondência
📭	caixa de correio aberta com bandeira abaixada	aberta bandeira caixa de correio aberta com bandeira abaixada caixa de correspondência aberta com bandeira abaixada caixa de correspondência aberta e vazia correspondência
📮	caixa de correio	caixa carta correio correspondência enviar
📯	corneta postal	corneta correios postal
📰	jornal	jornal notícias
📱	telefone celular	celular telefone telefone móvel
📲	telefone celular com seta	celular chamada fazer ligar receber seta smartphone telefone
📳	modo vibratório	cel celular modo modo vibratório smartphone telefone vibração
📴	telefone celular desligado	celular desligado desligue o celular smartphone telefone
📵	proibido o uso de telefone celular	cel celular não permitidos proibido sem smartphone telefone
📶	barras de sinal	antena antena com barras barras de sinal celular conexão força do sinal internet sinais de telefonia móvel telefone
📷	câmera	câmera foto selfie vídeo
📸	câmera com flash	câmera flash foto fotografia vídeo
📹	câmera de vídeo	câmera filmadora vídeo
📺	televisão	canal televisão TV vídeo
📻	rádio	rádio radiola som vídeo
📼	videocassete	cassete fita vhs vídeo videocassete
📽	projetor de filmes	cinema filme projetor projetor de filmes vídeo
📿	rosário de oração	acessório oração religião reza rosário rosário de oração terço
🔀	botão de músicas aleatórias	botão de músicas aleatórias cruzadas flechas seta setas setas cruzadas em direção à direita
🔁	botão de repetir	botão de repetir flechas horário repetir sentido horário seta setas setas em sentido horário
🔂	botão de repetir uma única faixa	botão de repetir botão de repetir uma única faixa horário número 1 repetir repetir uma vez sentido horário seta setas setas em sentido horário com número 1 uma vez
🔃	setas verticais no sentido horário	flechas recarregar sentido horário seta setas setas em sentido horário na vertical setas verticais no sentido horário símbolo de recarregar
🔄	botão de setas em sentido anti-horário	anti-horário atualizar botão de setas em sentido anti-horário botão de setas no sentido anti-horário sentido anti-horário seta setas setas em sentido anti-horário
🔅	botão de diminuir brilho	botão de diminuir brilho brilho diminuir escurecer símbolo para reduzir brilho
🔆	botão de aumentar brilho	aumentar brilho botão de aumentar brilho brilho símbolo para aumentar brilho
🔇	alto-falante silenciado	alto-falante calar mudo mute quieto silenciar silêncio som
🔈	alto-falante com volume baixo	alto-falante baixo mudo música silêncio som volume
🔉	alto-falante com volume médio	alto-falante baixo diminuir médio som volume
🔊	alto-falante com volume alto	alto alto-falante gritar música som volume
🔋	pilha	bateria pilha
🔌	tomada elétrica	cabo elétrica eletricidade energia plugue tomada
🔍	lupa para a esquerda	aumento busca esquerda ferramenta lente lupa pesquisa procura
🔎	lupa para a direita	aumento busca direita ferramenta lente lupa pesquisa procura
🔏	cadeado com caneta	cadeado caneta privacidade privado tinteiro
🔐	cadeado fechado com chave	cadeado chave fechado seguro trancado
🔑	chave	chave senha trancado trancar
🔒	cadeado	cadeado fechado trancado
🔓	cadeado aberto	aberto cadeado destrancado
🔔	sino	capela sino
🔕	sino silenciado	mudo notificação proibido quieto sem som silêncio silencioso sino
🔖	marcador de página	livro marcador página
🔗	link	anéis corrente dois link símbolo vínculo
🔘	botão de opção	botão botão de opção geométrico rádio
🔙	seta "BACK"	flecha seta seta "BACK" seta para a esquerda seta para voltar voltar voltar com seta para a esquerda
🔚	seta "END"	fim fim com seta para a esquerda final seta seta "END" seta para a esquerda seta para ir para o fim
🔛	seta "ON!"	flecha marca on ON! seta seta "ON!" seta “ON”
🔜	seta "SOON"	“Soon” com seta para a direita em breve flecha seta seta "SOON" símbolo “Soon” soon
🔝	seta "TOP"	cima para cima seta seta "TOP seta "TOP" seta para cima símbolo top top top com seta para cima
🔞	proibido para menores de 18 anos	18 anos dezoito idade menor menores proibido restrição
🔟	tecla: 10	tecla
🔠	letras latinas maiúsculas	ABCD caracteres latinos maiúsculos digitação inserir caracteres latinos maiúsculos latinas letras maiúsculas maiúsculos
🔡	letras latinas minúsculas	abcd caracteres latinos minúsculos digitação latinas latino letras minúsculas minúsculos
🔢	números	1234 digitação inserir números números
🔣	símbolos	〒♪&% digitação inserir símbolos símbolos
🔤	letras latinas	abc ABC alfabeto digitação inglês inserir alfabeto latino latinas latino letras
🔥	fogo	chama fogo
🔦	lanterna	elétrica ferramenta lanterna luz
🔧	chave inglesa	chave ferramenta inglesa obra reforma
🔨	martelo	construção ferramenta martelada martelo reparo
🔩	porca e parafuso	construção ferramenta parafuso porca
🔪	faca de cozinha	chef cozinhar faca faca de cozinha
🔫	pistola d’água	água arma ferramenta pistola pistola d’água revólver
🔬	microscópio	ciência ferramenta microscópico microscópio
🔭	telescópio	ciência ferramenta telescópio
🔮	bola de cristal	adivinhação bola cristal destino futuro prever
🔯	estrela de seis pontas	adivinhação destino estrela de seis pontas seis pontas
🔰	símbolo japonês de principiante	folha verde e amarela iniciante japonês símbolo japonês de principiante símbolo japonês para iniciante verde e amarela verde e amarelo
🔱	emblema de tridente	âncora emblema emblema de tridente ferramenta navio símbolo de tridente tridente
🔲	botão quadrado preto	botão botão quadrado preto botão quadrado preto e branco geométrico quadrado
🔳	botão quadrado branco	botão botão quadrado branco botão quadrado branco e preto quadrado
🔴	círculo vermelho	bola vermelha círculo círculo vermelho grande geométrico vermelho
🔵	círculo azul	azul bolinha azul círculo círculo azul grande geométrico
🔶	losango laranja grande	cor de laranja diamante diamante cor de laranja grande diamante laranja grande geométrico laranja losango losango laranja grande
🔷	losango azul grande	azul balão diamante diamante azul grande geométrico losango losango azul grande
🔸	losango laranja pequeno	cor de laranja diamante diamante cor de laranja pequeno diamante laranja pequeno geométrico laranja losango losango laranja pequeno
🔹	losango azul pequeno	azul diamante diamante azul pequeno geométrico losango losango azul pequeno
🔺	triângulo vermelho para cima	geométrico triângulo triângulo vermelho apontando para cima triangulo vermelho para cima triângulo vermelho para cima vermelho
🔻	triângulo vermelho para baixo	geométrico triângulo triângulo vermelho apontando para baixo triangulo vermelho para baixo triângulo vermelho para baixo vermelho
🔼	botão apontando para cima	acima botão botão apontando para cima botão de triângulo apontando para cima para cima seta triângulo triângulo apontando para cima vermelho
🔽	botão apontando para baixo	botão botão apontando para baixo botão de triângulo apontando para baixo para baixo seta triângulo triângulo apontando para baixo vermelho
🕉	om	hindu om religião
🕊	pomba branca	animal ave branca pássaro paz pomba pomba branca
🕋	caaba islã	caaba islã islã muçulmano religião
🕌	mesquita	islã mesquita muçulmano religião
🕍	sinagoga	judaísmo judeu judia religião sinagoga templo
🕎	menorá	candelabro candelabro judeu castiçal judaísmo memorah menorá religião
🕐	1 hora	1 hora 13h 1h 1h00 relógio uma
🕑	2 horas	14h 2 horas 2h 2h00 duas relógio
🕒	3 horas	15h 3 horas 3:00 3h00 hora horário relógio três
🕓	4 horas	4 horas 4:00 4h00 horário quatro relógio
🕔	5 horas	5 horas 5h00 cinco relógio
🕕	6 horas	18h 6 horas 6h00 relógio seis
🕖	7 horas	19h 7 horas 7h00 relógio sete
🕗	8 horas	8 horas 8:00 8h00 hora oito relógio
🕘	9 horas	21h 9 horas 9h00 nove relógio
🕙	10 horas	10 horas 10h00 22h dez relógio
🕚	11 horas	11 horas 11:00 11h00 onze relógio
🕛	12 horas	12 horas 12h00 doze meia-noite meio-dia relógio
🕜	uma e meia	1:30 13:30 13h30 1h30 relógio uma e meia
🕝	duas e meia	2:30 2h30 duas e meia relógio
🕞	três e meia	3:30 3h30 relógio três e meia
🕟	quatro e meia	4h30 quatro e meia relógio
🕠	cinco e meia	17h30 5h30 cinco e meia relógio
🕡	seis e meia	18h30 6h30 relógio seis e meia
🕢	sete e meia	7:30 7h30 relógio sete e meia
🕣	oito e meia	8:30 8h30 oito e meia relógio
🕤	nove e meia	9:30 9h30 hora nove e meia relógio
🕥	dez e meia	10h30 22h30 dez e meia relógio
🕦	onze e meia	11h30 23h30 onze e meia relógio
🕧	doze e meia	12h30 doze e meia relógio
🕯	vela	acesa luz vela
🕰	relógio de mesa	relógio relógio antigo relógio de mesa
🕳	buraco	buraco buraco no chão
🕴	homem de terno levitando	homem homem de terno homem de terno levitando terno
🕴🏻	homem de terno levitando: pele clara	homem homem de terno homem de terno levitando pele clara terno
🕴🏼	homem de terno levitando: pele morena clara	homem homem de terno homem de terno levitando pele morena clara terno
🕴🏽	homem de terno levitando: pele morena	homem homem de terno homem de terno levitando pele morena terno
🕴🏾	homem de terno levitando: pele morena escura	homem homem de terno homem de terno levitando pele morena escura terno
🕴🏿	homem de terno levitando: pele escura	homem homem de terno homem de terno levitando pele escura terno
🕵	detetive	detetive espião investigador rosto rosto com lupa
🕵‍♀	detetive mulher	detetive espiã espionar investigadora investigar mulher
🕵‍♂	detetive homem	detetive homem espião homem investigador
🕵🏻	detetive: pele clara	detetive espião investigador pele clara rosto rosto com lupa
🕵🏻‍♀	detetive mulher: pele clara	detetive espiã espionar investigadora investigar mulher pele clara
🕵🏻‍♂	detetive homem: pele clara	detetive homem espião homem investigador pele clara
🕵🏼	detetive: pele morena clara	detetive espião investigador pele morena clara rosto rosto com lupa
🕵🏼‍♀	detetive mulher: pele morena clara	detetive espiã espionar investigadora investigar mulher pele morena clara
🕵🏼‍♂	detetive homem: pele morena clara	detetive homem espião homem investigador pele morena clara
🕵🏽	detetive: pele morena	detetive espião investigador pele morena rosto rosto com lupa
🕵🏽‍♀	detetive mulher: pele morena	detetive espiã espionar investigadora investigar mulher pele morena
🕵🏽‍♂	detetive homem: pele morena	detetive homem espião homem investigador pele morena
🕵🏾	detetive: pele morena escura	detetive espião investigador pele morena escura rosto rosto com lupa
🕵🏾‍♀	detetive mulher: pele morena escura	detetive espiã espionar investigadora investigar mulher pele morena escura
🕵🏾‍♂	detetive homem: pele morena escura	detetive homem espião homem investigador pele morena escura
🕵🏿	detetive: pele escura	detetive espião investigador pele escura rosto rosto com lupa
🕵🏿‍♀	detetive mulher: pele escura	detetive espiã espionar investigadora investigar mulher pele escura
🕵🏿‍♂	detetive homem: pele escura	detetive homem espião homem investigador pele escura
🕶	óculos escuros	óculos óculos de sol óculos escuros
🕷	aranha	animal aranha dias das bruxas halloween inseto
🕸	teia de aranha	aranha halloween inseto teia teia de aranha
🕹	joystick	atari controle game jogo joystick video videogame
🕺	homem dançando	dançando homem
🕺🏻	homem dançando: pele clara	dançando homem pele clara
🕺🏼	homem dançando: pele morena clara	dançando homem pele morena clara
🕺🏽	homem dançando: pele morena	dançando homem pele morena
🕺🏾	homem dançando: pele morena escura	dançando homem pele morena escura
🕺🏿	homem dançando: pele escura	dançando homem pele escura
🖇	clipes de papel conectados	clipe clipes clipes de papel clipes de papel conectados
🖊	caneta	caneta esferográfica tinteiro
🖋	caneta tinteiro	caneta destro tinteiro
🖌	pincel	pincel pintando pintar
🖍	giz de cera	cera desenho giz vermelho
🖐	mão aberta com os dedos separados	5 aberta cinco dedos mão palma pare separados
🖐🏻	mão aberta com os dedos separados: pele clara	5 aberta cinco dedos mão palma pare pele clara separados
🖐🏼	mão aberta com os dedos separados: pele morena clara	5 aberta cinco dedos mão palma pare pele morena clara separados
🖐🏽	mão aberta com os dedos separados: pele morena	5 aberta cinco dedos mão palma pare pele morena separados
🖐🏾	mão aberta com os dedos separados: pele morena escura	5 aberta cinco dedos mão palma pare pele morena escura separados
🖐🏿	mão aberta com os dedos separados: pele escura	5 aberta cinco dedos mão palma pare pele escura separados
🖕	dedo do meio	dedo dedo do meio gesto ofensivo mão
🖕🏻	dedo do meio: pele clara	dedo dedo do meio gesto ofensivo mão pele clara
🖕🏼	dedo do meio: pele morena clara	dedo dedo do meio gesto ofensivo mão pele morena clara
🖕🏽	dedo do meio: pele morena	dedo dedo do meio gesto ofensivo mão pele morena
🖕🏾	dedo do meio: pele morena escura	dedo dedo do meio gesto ofensivo mão pele morena escura
🖕🏿	dedo do meio: pele escura	dedo dedo do meio gesto ofensivo mão pele escura
🖖	saudação vulcana	dedos jornada nas estrelas mão saudação saudação star trek saudação vulcana spock star trek startrek
🖖🏻	saudação vulcana: pele clara	dedos jornada nas estrelas mão pele clara saudação saudação star trek saudação vulcana spock star trek startrek
🖖🏼	saudação vulcana: pele morena clara	dedos jornada nas estrelas mão pele morena clara saudação saudação star trek saudação vulcana spock star trek startrek
🖖🏽	saudação vulcana: pele morena	dedos jornada nas estrelas mão pele morena saudação saudação star trek saudação vulcana spock star trek startrek
🖖🏾	saudação vulcana: pele morena escura	dedos jornada nas estrelas mão pele morena escura saudação saudação star trek saudação vulcana spock star trek startrek
🖖🏿	saudação vulcana: pele escura	dedos jornada nas estrelas mão pele escura saudação saudação star trek saudação vulcana spock star trek startrek
🖤	coração preto	coração negro preto s2
🖥	computador de mesa	computador computador de mesa desktop mesa monitor
🖨	impressora	acessório computador documento impressão impressora imprimir
🖱	mouse	acessório computador mouse
🖲	trackball	acessório bolinha computador mouse trackball
🖼	quadro emoldurado	arte emoldurado moldura museu pintura quadro
🗂	divisores de pastas	arquivo divisor índice organizador pasta
🗃	caixa de arquivos	arquivo caixa cartão documentos ficheiro
🗄	gavetas de escritório	arquivo escritório gabinete gavetas gavetas de escritório
🗑	lixeira	cesto lixeira lixo
🗒	bloco espiral	bloco caderno espiral
🗓	calendário espiral	bloco calendário data espiral
🗜	braçadeira	braçadeira compressão ferramenta morsa torno
🗝	chave antiga	antiga chave fechadura
🗞	jornal enrolado	enrolado jornal notícias
🗡	adaga	adaga arma faca
🗣	silhueta falando	berro cabeça falando grito silhueta voz
🗨	balão de diálogo à esquerda	azul balão conversa diálogo esquerda
🗯	balão de raiva à direita	balão briga conversa diálogo direita discurso discussão enérgico furioso irado raiva
🗳	urna eleitoral com cédula	cédula eleição eleitoral urna votar voto
🗺	mapa-múndi	geografia mapa mapa-múndi mundo
🗻	Monte Fuji	montanha Monte Fuji
🗼	Torre de Tóquio	Japão Tóquio torre Torre de Tóquio
🗽	Estátua da Liberdade	estátua Estátua da Liberdade liberdade
🗾	mapa do Japão	Japão mapa
🗿	moai	estátua moai moyai Moyai rosto
😀	rosto risonho	engraçado feliz lol rindo risada riso rosto rosto risonho sorridente
😁	rosto contente com olhos sorridentes	feliz olho olhos sorrindo rindo rosto rosto contente com olhos sorridentes rosto rindo com olhos sorridentes sorridente sorrindo sorriso sorriso aberto
😂	rosto chorando de rir	alegria chorando de rir engraçada engraçado gargalhada hahaha kkk lágrimas lágrimas de alegria rosto rosto chorando de rir rosto com lágrimas de alegria
😃	rosto risonho com olhos bem abertos	aberto boca feliz olhos arregalados risada risonho rosto rosto sorrindo com boca aberta sorridente sorrindo sorriso
😄	rosto risonho com olhos sorridentes	aberta boca engraçado feliz haha lol risada riso risonho sorridente sorriso
😅	rosto risonho com gota de suor	estressada estressado nervoso rindo rosto rosto risonho com gota de suor sorriso com suor frio sorriso mas com suor frio suando frio suor frio
😆	rosto risonho com olhos semicerrados	gargalhada gargalhando hahaha kkk olhos fechados rir rosto rosto risonho com olhos semicerrados sorriso com olhos fechados sorriso estilo XD
😇	rosto sorridente com auréola	anjinho anjo auréola inocente rosto rosto sorridente com auréola sorriso sorriso com auréola
😈	rosto sorridente com chifres	cara chifres diabinho diabo malícia rosto roxa sorridente sorriso
😉	rosto com olho piscando	flerte piscada rosto rosto com olho piscando rosto piscando
😊	rosto sorridente com olhos sorridentes	alegre encabulada envergonhada feliz fofo ruborizar satisfeita sim sorriso vergonha
😋	rosto saboreando comida	apetitoso comida gostosa delicioso gostoso nham rosto rosto com sorriso rosto saboreando rosto saboreando comida saboroso sorriso
😌	rosto aliviado	alívio em paz rosto rosto aliviado zen
😍	rosto sorridente com olhos de coração	amor apaixonado coração olhar apaixonado olhos olhos de coração paixão romance rosto rosto sorridente com olhos de coração
😎	rosto sorridente com óculos escuros	muito sol na boa óculos escuros rosto rosto sorridente com óculos escuros sol sorrindo sorrindo de óculos escuros sorriso de óculos to legal
😏	rosto com sorriso maroto	flerte rosto rosto com sorriso maroto sorriso maldoso sorriso malicioso sorriso maroto suspeito
😐	rosto neutro	neutro putz rosto rosto sem emoção sem comentários sem emoção sem reação
😑	rosto inexpressivo	aff inespressiva inespressivo nada a dizer rosto rosto inexpressivo sem comentários sem expressão tanto faz
😒	rosto aborrecido	aff blasé nada engraçado não achou graça não está feliz rosto rosto aborrecido rosto de que não achou graça rosto de quem não achou graça
😓	rosto cabisbaixo com gota de suor	rosto rosto cabisbaixo com gota de suor rosto com suor frio suando frio suor frio
😔	rosto deprimido	abatido chateado deprimido desanimado pensativo pra baixo rosto
😕	rosto confuso	confuso indeciso não entendi não tenho certeza rosto
😖	rosto perplexo	bravo frustrado indignado perplexo rosto
😗	rosto beijando	beijo rosto rosto beijando rosto com beijo
😘	rosto mandando um beijo	beijo flerte jogando beijos mandando beijo rosto rosto jogando beijos rosto mandando um beijo
😙	rosto beijando com olhos sorridentes	beijar e sorrir beijinho beijos flerte mandando beijo olhos sorrindo rosto rosto beijando com olhos sorridentes rosto beijando com um sorriso sorriso
😚	rosto beijando com olhos fechados	beijando beijando com os olhos fechados beijinho mandando beijo olhos fechados rosto rosto beijando com olhos fechados
😛	rosto mostrando a língua	língua para fora rosto rosto com língua para fora rosto mostrando a língua
😜	rosto piscando e com língua para fora	brincadeira língua para fora com piscadela piscadela piscando e mostrando a língua provocação rosto rosto piscando e com língua para fora
😝	rosto com olhos semicerrados e língua para fora	eca horrível língua para fora língua para fora com os olhos fechados olhos fechados rosto rosto com olhos semicerrados e língua para fora
😞	rosto desapontado	decepção desapontado desapontamento rosto rosto decepcionado triste
😟	rosto preocupado	decepcionado preocupado rosto
😠	rosto zangado	irado rosto zangado
😡	rosto furioso	bravo furioso irado rosto vermelho zangado
😢	rosto chorando	chorando choro lágrimas rosto triste
😣	rosto perseverante	concentração concentrado dor de cabeça foco perseverança perseverante rosto
😤	rosto soltando vapor pelo nariz	brava bravo furiosa furioso irritada irritado rosto rosto soltando vapor pelo nariz soltando fumaça triunfo vitória
😥	rosto triste, mas aliviado	aliviado decepcionado não rosto triste ufa
😦	rosto franzido com boca aberta	aberta assustado boca decepcionado inesperado rosto assustado rosto franzido com boca aberta uau
😧	rosto angustiado	angustiado rosto sofrendo
😨	rosto amedrontado	ansiedade assustado com medo medo preocupado rosto rosto amedrontado
😩	rosto desolado	aborrecido cansado cansei decepcionado desolado exausto infeliz perdi rosto
😪	rosto sonolento	cara de sono rosto rosto com sono rosto sonolento
😫	rosto cansado	cansado desesperado exausto rosto
😬	rosto expressando desagrado	careta fazendo careta rosto rosto expressando desagrado rosto fazendo careta sem graça
😭	rosto chorando aos berros	chorando chorando alto chorar infeliz lágrimas rosto rosto chorando aos berros triste
😮	rosto com boca aberta	boca boca aberta boquiaberto empatia pasmo rosto rosto com boca aberta
😮‍💨	rosto exalando	alívio assobio assopro cansaço cansada choque exalar exausta fumaça suspiro triste
😯	rosto surpreso	espantado rosto surpreso uau
😰	rosto ansioso com gota de suor	boca aberta nervoso rosto rosto ansioso com gota de suor rosto azul com suor frio suando frio suor frio
😱	rosto gritando de medo	assustada assustado gritando grito medo rosto susto temeroso
😲	rosto espantado	chocado estupefato rosto rosto espantado totalmente chocado
😳	rosto ruborizado	atordoado deslumbrado horrorizado impressionado rosto ruborizado vergonha
😴	rosto dormindo	boa noite cama cansada cansado cochilo dormindo dormir rosto soneca sono zzz
😵	rosto atordoado	acabado atordoado doente morto rosto tontura
😵‍💫	rosto com olhos em espiral	caramba confuso desnorteado eita espirais hipnotizado problema putz tonto tontura uau
😶	rosto sem boca	calada calado quieto rosto rosto sem boca sem boca sem comentários sem palavras
😶‍🌫	rosto nas nuvens	cabeça nas nuvens distraído rosto nas nuvens rosto no nevoeiro
😷	rosto com máscara médica	doente gripado máscara máscara médica resfriado rosto rosto com máscara rosto com máscara médica
😸	rosto de gato sorrindo com olhos sorridentes	gato rindo riso rosto sorrindo sorriso
😹	rosto de gato com lágrimas de alegria	alegria chorando choro engraçado felicidade feliz gato lágrimas rir risos rosto
😺	rosto de gato sorrindo	aberta animal boca feliz gato rosto sorrindo sorriso
😻	rosto de gato sorridente com olhos de coração	adorei amor apaixonado coração gato paixão rosto sorriso
😼	rosto de gato com sorriso irônico	gato irônico rosto sorriso
😽	rosto de gato mandando um beijo	beijando beijo fechado gato olho rosto
😾	rosto de gato mal-humorado	bico bravo gato mal-humorado rosto
😿	rosto de gato chorando	chorando choro gato lágrima rosto triste
🙀	rosto de gato desolado	choque desolado gato meu deus oh! rosto surpresa surpreso
🙁	rosto meio triste	rosto rosto meio triste triste tristeza tristinho
🙂	rosto levemente sorridente	feliz rosto rosto levemente sorridente rosto sorrindo sorriso sorriso leve
🙂‍↔	cabeça virando de um lado para o outro	balançar cabeça balançando na horizontal cabeça virando de um lado para o outro não negar
🙂‍↕	cabeça balançando na vertical	cabeça balançando na vertical confirmação sim
🙃	rosto de cabeça para baixo	de cabeça para baixo rosto de cabeça para baixo rosto invertido
🙄	rosto com olhos revirados	olhando para cima olhos revirando os olhos rolando os olhos rosto rosto com olhos revirados tanto faz virando os olhos
🙅	pessoa fazendo gesto de “não”	de jeito nenhum gesto mão não proibido sem chance
🙅‍♀	mulher fazendo gesto de “não”	gesto mão mulher mulher fazendo gesto de “não” proibido
🙅‍♂	homem fazendo gesto de “não”	gesto homem homem fazendo gesto de “não” mão menino não proibido proibir
🙅🏻	pessoa fazendo gesto de “não”: pele clara	de jeito nenhum gesto mão não pele clara proibido sem chance
🙅🏻‍♀	mulher fazendo gesto de “não”: pele clara	gesto mão mulher mulher fazendo gesto de “não” pele clara proibido
🙅🏻‍♂	homem fazendo gesto de “não”: pele clara	gesto homem homem fazendo gesto de “não” mão menino não pele clara proibido proibir
🙅🏼	pessoa fazendo gesto de “não”: pele morena clara	de jeito nenhum gesto mão não pele morena clara proibido sem chance
🙅🏼‍♀	mulher fazendo gesto de “não”: pele morena clara	gesto mão mulher mulher fazendo gesto de “não” pele morena clara proibido
🙅🏼‍♂	homem fazendo gesto de “não”: pele morena clara	gesto homem homem fazendo gesto de “não” mão menino não pele morena clara proibido proibir
🙅🏽	pessoa fazendo gesto de “não”: pele morena	de jeito nenhum gesto mão não pele morena proibido sem chance
🙅🏽‍♀	mulher fazendo gesto de “não”: pele morena	gesto mão mulher mulher fazendo gesto de “não” pele morena proibido
🙅🏽‍♂	homem fazendo gesto de “não”: pele morena	gesto homem homem fazendo gesto de “não” mão menino não pele morena proibido proibir
🙅🏾	pessoa fazendo gesto de “não”: pele morena escura	de jeito nenhum gesto mão não pele morena escura proibido sem chance
🙅🏾‍♀	mulher fazendo gesto de “não”: pele morena escura	gesto mão mulher mulher fazendo gesto de “não” pele morena escura proibido
🙅🏾‍♂	homem fazendo gesto de “não”: pele morena escura	gesto homem homem fazendo gesto de “não” mão menino não pele morena escura proibido proibir
🙅🏿	pessoa fazendo gesto de “não”: pele escura	de jeito nenhum gesto mão não pele escura proibido sem chance
🙅🏿‍♀	mulher fazendo gesto de “não”: pele escura	gesto mão mulher mulher fazendo gesto de “não” pele escura proibido
🙅🏿‍♂	homem fazendo gesto de “não”: pele escura	gesto homem homem fazendo gesto de “não” mão menino não pele escura proibido proibir
🙆	pessoa fazendo gesto de “OK”	exercício gesto gesto para OK mão mãos para cima OK pessoa pessoa fazendo gesto de “OK”
🙆‍♀	mulher fazendo gesto de “OK”	gesto mão mulher mulher fazendo gesto de “OK” OK
🙆‍♂	homem fazendo gesto de “OK”	cabeça exercício gesto homem mão menino nossa ok
🙆🏻	pessoa fazendo gesto de “OK”: pele clara	exercício gesto gesto para OK mão mãos para cima OK pele clara pessoa pessoa fazendo gesto de “OK”
🙆🏻‍♀	mulher fazendo gesto de “OK”: pele clara	gesto mão mulher mulher fazendo gesto de “OK” OK pele clara
🙆🏻‍♂	homem fazendo gesto de “OK”: pele clara	cabeça exercício gesto homem mão menino nossa ok pele clara
🙆🏼	pessoa fazendo gesto de “OK”: pele morena clara	exercício gesto gesto para OK mão mãos para cima OK pele morena clara pessoa pessoa fazendo gesto de “OK”
🙆🏼‍♀	mulher fazendo gesto de “OK”: pele morena clara	gesto mão mulher mulher fazendo gesto de “OK” OK pele morena clara
🙆🏼‍♂	homem fazendo gesto de “OK”: pele morena clara	cabeça exercício gesto homem mão menino nossa ok pele morena clara
🙆🏽	pessoa fazendo gesto de “OK”: pele morena	exercício gesto gesto para OK mão mãos para cima OK pele morena pessoa pessoa fazendo gesto de “OK”
🙆🏽‍♀	mulher fazendo gesto de “OK”: pele morena	gesto mão mulher mulher fazendo gesto de “OK” OK pele morena
🙆🏽‍♂	homem fazendo gesto de “OK”: pele morena	cabeça exercício gesto homem mão menino nossa ok pele morena
🙆🏾	pessoa fazendo gesto de “OK”: pele morena escura	exercício gesto gesto para OK mão mãos para cima OK pele morena escura pessoa pessoa fazendo gesto de “OK”
🙆🏾‍♀	mulher fazendo gesto de “OK”: pele morena escura	gesto mão mulher mulher fazendo gesto de “OK” OK pele morena escura
🙆🏾‍♂	homem fazendo gesto de “OK”: pele morena escura	cabeça exercício gesto homem mão menino nossa ok pele morena escura
🙆🏿	pessoa fazendo gesto de “OK”: pele escura	exercício gesto gesto para OK mão mãos para cima OK pele escura pessoa pessoa fazendo gesto de “OK”
🙆🏿‍♀	mulher fazendo gesto de “OK”: pele escura	gesto mão mulher mulher fazendo gesto de “OK” OK pele escura
🙆🏿‍♂	homem fazendo gesto de “OK”: pele escura	cabeça exercício gesto homem mão menino nossa ok pele escura
🙇	pessoa fazendo reverência	arrependimento desculpa desculpe gesto meditação perdão pessoa pessoa fazendo reverência reverência reverência respeitosa
🙇‍♀	mulher fazendo reverência	desculpas desculpe gesto meditação meditar mulher mulher fazendo reverência mulher pedindo desculpas respeito reverência
🙇‍♂	homem fazendo reverência	desculpas gesto homem homem fazendo reverência homem pedindo desculpas respeito reverência
🙇🏻	pessoa fazendo reverência: pele clara	arrependimento desculpa desculpe gesto meditação pele clara perdão pessoa pessoa fazendo reverência reverência reverência respeitosa
🙇🏻‍♀	mulher fazendo reverência: pele clara	desculpas desculpe gesto meditação meditar mulher mulher fazendo reverência mulher pedindo desculpas pele clara respeito reverência
🙇🏻‍♂	homem fazendo reverência: pele clara	desculpas gesto homem homem fazendo reverência homem pedindo desculpas pele clara respeito reverência
🙇🏼	pessoa fazendo reverência: pele morena clara	arrependimento desculpa desculpe gesto meditação pele morena clara perdão pessoa pessoa fazendo reverência reverência reverência respeitosa
🙇🏼‍♀	mulher fazendo reverência: pele morena clara	desculpas desculpe gesto meditação meditar mulher mulher fazendo reverência mulher pedindo desculpas pele morena clara respeito reverência
🙇🏼‍♂	homem fazendo reverência: pele morena clara	desculpas gesto homem homem fazendo reverência homem pedindo desculpas pele morena clara respeito reverência
🙇🏽	pessoa fazendo reverência: pele morena	arrependimento desculpa desculpe gesto meditação pele morena perdão pessoa pessoa fazendo reverência reverência reverência respeitosa
🙇🏽‍♀	mulher fazendo reverência: pele morena	desculpas desculpe gesto meditação meditar mulher mulher fazendo reverência mulher pedindo desculpas pele morena respeito reverência
🙇🏽‍♂	homem fazendo reverência: pele morena	desculpas gesto homem homem fazendo reverência homem pedindo desculpas pele morena respeito reverência
🙇🏾	pessoa fazendo reverência: pele morena escura	arrependimento desculpa desculpe gesto meditação pele morena escura perdão pessoa pessoa fazendo reverência reverência reverência respeitosa
🙇🏾‍♀	mulher fazendo reverência: pele morena escura	desculpas desculpe gesto meditação meditar mulher mulher fazendo reverência mulher pedindo desculpas pele morena escura respeito reverência
🙇🏾‍♂	homem fazendo reverência: pele morena escura	desculpas gesto homem homem fazendo reverência homem pedindo desculpas pele morena escura respeito reverência
🙇🏿	pessoa fazendo reverência: pele escura	arrependimento desculpa desculpe gesto meditação pele escura perdão pessoa pessoa fazendo reverência reverência reverência respeitosa
🙇🏿‍♀	mulher fazendo reverência: pele escura	desculpas desculpe gesto meditação meditar mulher mulher fazendo reverência mulher pedindo desculpas pele escura respeito reverência
🙇🏿‍♂	homem fazendo reverência: pele escura	desculpas gesto homem homem fazendo reverência homem pedindo desculpas pele escura respeito reverência
🙈	macaco que não vê nada	envergonhado macaco não veja o mal não vi nada olhos tapados vergonha
🙉	macaco que não ouve nada	macaco não ouça o mal não ouço não ouve nada não quero ouvir ouvidos tapados
🙊	macaco que não fala nada	animal boca tapada macaco não não fale nada não posso contar não posso falar segredo silencio ups
🙋	pessoa levantando a mão	dúvida eu eu sei feliz gesto levantando a mão levantar a mão mão pessoa pessoa levantando a mão
🙋‍♀	mulher levantando a mão	gesto mão mulher mulher levantando a mão pedir a palavra
🙋‍♂	homem levantando a mão	eu eu sei gesto homem homem levantando a mão levantando a mão mão menino pedir a palavra pergunta voluntário
🙋🏻	pessoa levantando a mão: pele clara	dúvida eu eu sei feliz gesto levantando a mão levantar a mão mão pele clara pessoa pessoa levantando a mão
🙋🏻‍♀	mulher levantando a mão: pele clara	gesto mão mulher mulher levantando a mão pedir a palavra pele clara
🙋🏻‍♂	homem levantando a mão: pele clara	eu eu sei gesto homem homem levantando a mão levantando a mão mão menino pedir a palavra pele clara pergunta voluntário
🙋🏼	pessoa levantando a mão: pele morena clara	dúvida eu eu sei feliz gesto levantando a mão levantar a mão mão pele morena clara pessoa pessoa levantando a mão
🙋🏼‍♀	mulher levantando a mão: pele morena clara	gesto mão mulher mulher levantando a mão pedir a palavra pele morena clara
🙋🏼‍♂	homem levantando a mão: pele morena clara	eu eu sei gesto homem homem levantando a mão levantando a mão mão menino pedir a palavra pele morena clara pergunta voluntário
🙋🏽	pessoa levantando a mão: pele morena	dúvida eu eu sei feliz gesto levantando a mão levantar a mão mão pele morena pessoa pessoa levantando a mão
🙋🏽‍♀	mulher levantando a mão: pele morena	gesto mão mulher mulher levantando a mão pedir a palavra pele morena
🙋🏽‍♂	homem levantando a mão: pele morena	eu eu sei gesto homem homem levantando a mão levantando a mão mão menino pedir a palavra pele morena pergunta voluntário
🙋🏾	pessoa levantando a mão: pele morena escura	dúvida eu eu sei feliz gesto levantando a mão levantar a mão mão pele morena escura pessoa pessoa levantando a mão
🙋🏾‍♀	mulher levantando a mão: pele morena escura	gesto mão mulher mulher levantando a mão pedir a palavra pele morena escura
🙋🏾‍♂	homem levantando a mão: pele morena escura	eu eu sei gesto homem homem levantando a mão levantando a mão mão menino pedir a palavra pele morena escura pergunta voluntário
🙋🏿	pessoa levantando a mão: pele escura	dúvida eu eu sei feliz gesto levantando a mão levantar a mão mão pele escura pessoa pessoa levantando a mão
🙋🏿‍♀	mulher levantando a mão: pele escura	gesto mão mulher mulher levantando a mão pedir a palavra pele escura
🙋🏿‍♂	homem levantando a mão: pele escura	eu eu sei gesto homem homem levantando a mão levantando a mão mão menino pedir a palavra pele escura pergunta voluntário
🙌	mãos para cima	ambas as mãos comemoração levantando ambas as mãos para comemorar mãos para cima viva
🙌🏻	mãos para cima: pele clara	ambas as mãos comemoração levantando ambas as mãos para comemorar mãos para cima pele clara viva
🙌🏼	mãos para cima: pele morena clara	ambas as mãos comemoração levantando ambas as mãos para comemorar mãos para cima pele morena clara viva
🙌🏽	mãos para cima: pele morena	ambas as mãos comemoração levantando ambas as mãos para comemorar mãos para cima pele morena viva
🙌🏾	mãos para cima: pele morena escura	ambas as mãos comemoração levantando ambas as mãos para comemorar mãos para cima pele morena escura viva
🙌🏿	mãos para cima: pele escura	ambas as mãos comemoração levantando ambas as mãos para comemorar mãos para cima pele escura viva
🙍	franzindo a sobrancelha	brava bravo chateada chateado franzindo a sobrancelha franzindo a testa gesto pessoa pessoa franzindo a sobrancelha triste
🙍‍♀	mulher franzindo a sobrancelha	carrancuda desconfiada mulher mulher franzindo a sobrancelha
🙍‍♂	homem franzindo a sobrancelha	carrancudo chateado desconfiado gesto homem homem franzindo a sobrancelha magoado menino
🙍🏻	franzindo a sobrancelha: pele clara	brava bravo chateada chateado franzindo a sobrancelha franzindo a testa gesto pele clara pessoa pessoa franzindo a sobrancelha triste
🙍🏻‍♀	mulher franzindo a sobrancelha: pele clara	carrancuda desconfiada mulher mulher franzindo a sobrancelha pele clara
🙍🏻‍♂	homem franzindo a sobrancelha: pele clara	carrancudo chateado desconfiado gesto homem homem franzindo a sobrancelha magoado menino pele clara
🙍🏼	franzindo a sobrancelha: pele morena clara	brava bravo chateada chateado franzindo a sobrancelha franzindo a testa gesto pele morena clara pessoa pessoa franzindo a sobrancelha triste
🙍🏼‍♀	mulher franzindo a sobrancelha: pele morena clara	carrancuda desconfiada mulher mulher franzindo a sobrancelha pele morena clara
🙍🏼‍♂	homem franzindo a sobrancelha: pele morena clara	carrancudo chateado desconfiado gesto homem homem franzindo a sobrancelha magoado menino pele morena clara
🙍🏽	franzindo a sobrancelha: pele morena	brava bravo chateada chateado franzindo a sobrancelha franzindo a testa gesto pele morena pessoa pessoa franzindo a sobrancelha triste
🙍🏽‍♀	mulher franzindo a sobrancelha: pele morena	carrancuda desconfiada mulher mulher franzindo a sobrancelha pele morena
🙍🏽‍♂	homem franzindo a sobrancelha: pele morena	carrancudo chateado desconfiado gesto homem homem franzindo a sobrancelha magoado menino pele morena
🙍🏾	franzindo a sobrancelha: pele morena escura	brava bravo chateada chateado franzindo a sobrancelha franzindo a testa gesto pele morena escura pessoa pessoa franzindo a sobrancelha triste
🙍🏾‍♀	mulher franzindo a sobrancelha: pele morena escura	carrancuda desconfiada mulher mulher franzindo a sobrancelha pele morena escura
🙍🏾‍♂	homem franzindo a sobrancelha: pele morena escura	carrancudo chateado desconfiado gesto homem homem franzindo a sobrancelha magoado menino pele morena escura
🙍🏿	franzindo a sobrancelha: pele escura	brava bravo chateada chateado franzindo a sobrancelha franzindo a testa gesto pele escura pessoa pessoa franzindo a sobrancelha triste
🙍🏿‍♀	mulher franzindo a sobrancelha: pele escura	carrancuda desconfiada mulher mulher franzindo a sobrancelha pele escura
🙍🏿‍♂	homem franzindo a sobrancelha: pele escura	carrancudo chateado desconfiado gesto homem homem franzindo a sobrancelha magoado menino pele escura
🙎	pessoa fazendo bico	beicinho beiço careta chateada chateado emburrada emburrado fazendo bico gesto pessoa pessoa fazendo bico
🙎‍♀	mulher fazendo bico	bico cara feia mulher mulher fazendo bico
🙎‍♂	homem fazendo bico	apontando bico cara feia gesto homem homem fazendo bico homen apontando
🙎🏻	pessoa fazendo bico: pele clara	beicinho beiço careta chateada chateado emburrada emburrado fazendo bico gesto pele clara pessoa pessoa fazendo bico
🙎🏻‍♀	mulher fazendo bico: pele clara	bico cara feia mulher mulher fazendo bico pele clara
🙎🏻‍♂	homem fazendo bico: pele clara	apontando bico cara feia gesto homem homem fazendo bico homen apontando pele clara
🙎🏼	pessoa fazendo bico: pele morena clara	beicinho beiço careta chateada chateado emburrada emburrado fazendo bico gesto pele morena clara pessoa pessoa fazendo bico
🙎🏼‍♀	mulher fazendo bico: pele morena clara	bico cara feia mulher mulher fazendo bico pele morena clara
🙎🏼‍♂	homem fazendo bico: pele morena clara	apontando bico cara feia gesto homem homem fazendo bico homen apontando pele morena clara
🙎🏽	pessoa fazendo bico: pele morena	beicinho beiço careta chateada chateado emburrada emburrado fazendo bico gesto pele morena pessoa pessoa fazendo bico
🙎🏽‍♀	mulher fazendo bico: pele morena	bico cara feia mulher mulher fazendo bico pele morena
🙎🏽‍♂	homem fazendo bico: pele morena	apontando bico cara feia gesto homem homem fazendo bico homen apontando pele morena
🙎🏾	pessoa fazendo bico: pele morena escura	beicinho beiço careta chateada chateado emburrada emburrado fazendo bico gesto pele morena escura pessoa pessoa fazendo bico
🙎🏾‍♀	mulher fazendo bico: pele morena escura	bico cara feia mulher mulher fazendo bico pele morena escura
🙎🏾‍♂	homem fazendo bico: pele morena escura	apontando bico cara feia gesto homem homem fazendo bico homen apontando pele morena escura
🙎🏿	pessoa fazendo bico: pele escura	beicinho beiço careta chateada chateado emburrada emburrado fazendo bico gesto pele escura pessoa pessoa fazendo bico
🙎🏿‍♀	mulher fazendo bico: pele escura	bico cara feia mulher mulher fazendo bico pele escura
🙎🏿‍♂	homem fazendo bico: pele escura	apontando bico cara feia gesto homem homem fazendo bico homen apontando pele escura
🙏	mãos juntas	gesto mão mãos juntas reza rezando rezar
🙏🏻	mãos juntas: pele clara	gesto mão mãos juntas pele clara reza rezando rezar
🙏🏼	mãos juntas: pele morena clara	gesto mão mãos juntas pele morena clara reza rezando rezar
🙏🏽	mãos juntas: pele morena	gesto mão mãos juntas pele morena reza rezando rezar
🙏🏾	mãos juntas: pele morena escura	gesto mão mãos juntas pele morena escura reza rezando rezar
🙏🏿	mãos juntas: pele escura	gesto mão mãos juntas pele escura reza rezando rezar
🚀	foguete	espaço foguete veículo
🚁	helicóptero	helicóptero veículo viagem viajar voo
🚂	locomotiva	locomotiva trem vapor veículo
🚃	vagão de trem	bonde elétrico ferroviário transporte trem trólebus vagão veículo
🚄	trem de alta velocidade	alta bala japonês trem trens veículo velocidade veloz
🚅	trem de alta velocidade japonês	bala ferrovia japão trem velocidade veloz viagem
🚆	trem	ferrovia trem veículo
🚇	metrô	metrô trem túnel túnel subterrâneo veículo
🚈	trem urbano	chegada cheguei leve trem trem urbano veículo
🚉	estação	estação estação de trem metrô trem
🚊	bonde elétrico	bonde elétrico trólebus veículo
🚋	bonde	bonde bonde elétrico carro trólebus veículo
🚌	ônibus	ônibus transporte público veículo
🚍	ônibus se aproximando	ônibus ônibus se aproximando se aproximando veículo
🚎	trólebus	bonde elétrico ônibus ônibus movido a eletricidade trólebus veículo
🚏	ponto de ônibus	bus busão ônibus ponto ponto de ônibus transporte público
🚐	van	mini ônibus ônibus van veículo veraneio
🚑	ambulância	ambulância veículo
🚒	carro do corpo de bombeiros	bombeiro caminhão do corpo de bombeiros carro carro do corpo de bombeiros fogo incêndio veículo
🚓	viatura policial	carro patrulha polícia veículo viatura policial
🚔	viatura policial se aproximando	polícia veículo viatura policial viatura policial se aproximando
🚕	táxi	táxi veículo
🚖	táxi se aproximando	chegada táxi transporte veículo
🚗	carro	automóvel carro veículo
🚘	carro se aproximando	automóvel carona carro carro se aproximando chegada se aproximando veículo
🚙	SUV	carro SUV trailer veículo veículo recreacional
🚚	caminhão de entrega	caminhão caminhão de entrega veículo
🚛	caminhão	caminhão caminhão articulado semi trailer veículo
🚜	trator	obra trator veículo
🚝	monotrilho	monotrilho trem veículo
🚞	estrada de ferro na montanha	carro estrada de ferro estrada de ferro na montanha montanha teleférico veículo
🚟	estrada de ferro suspensa	estrada de ferro estrada de ferro suspensa suspensão trem veículo
🚠	teleférico de montanha	bonde cabo cabo suspenso usado em teleféricos nas montanhas montanha teleférico teleférico na montanha veículo
🚡	teleférico	aérea bonde gôndola linha teleférico veículo
🚢	navio	aquático barco cruzeiro férias navio veículo viagem
🚣	pessoa remando	barco bote canoa mar oceano pessoa remo rio
🚣‍♀	mulher remando	barco caiaque canoa esporte garota menina mulher pescaria remadora remando remo rio
🚣‍♂	homem remando	esporte homem homem remando remador remo
🚣🏻	pessoa remando: pele clara	barco bote canoa mar oceano pele clara pessoa remo rio
🚣🏻‍♀	mulher remando: pele clara	barco caiaque canoa esporte garota menina mulher pele clara pescaria remadora remando remo rio
🚣🏻‍♂	homem remando: pele clara	esporte homem homem remando pele clara remador remo
🚣🏼	pessoa remando: pele morena clara	barco bote canoa mar oceano pele morena clara pessoa remo rio
🚣🏼‍♀	mulher remando: pele morena clara	barco caiaque canoa esporte garota menina mulher pele morena clara pescaria remadora remando remo rio
🚣🏼‍♂	homem remando: pele morena clara	esporte homem homem remando pele morena clara remador remo
🚣🏽	pessoa remando: pele morena	barco bote canoa mar oceano pele morena pessoa remo rio
🚣🏽‍♀	mulher remando: pele morena	barco caiaque canoa esporte garota menina mulher pele morena pescaria remadora remando remo rio
🚣🏽‍♂	homem remando: pele morena	esporte homem homem remando pele morena remador remo
🚣🏾	pessoa remando: pele morena escura	barco bote canoa mar oceano pele morena escura pessoa remo rio
🚣🏾‍♀	mulher remando: pele morena escura	barco caiaque canoa esporte garota menina mulher pele morena escura pescaria remadora remando remo rio
🚣🏾‍♂	homem remando: pele morena escura	esporte homem homem remando pele morena escura remador remo
🚣🏿	pessoa remando: pele escura	barco bote canoa mar oceano pele escura pessoa remo rio
🚣🏿‍♀	mulher remando: pele escura	barco caiaque canoa esporte garota menina mulher pele escura pescaria remadora remando remo rio
🚣🏿‍♂	homem remando: pele escura	esporte homem homem remando pele escura remador remo
🚤	lancha	barco férias lancha praia veículo verão
🚥	semáforo horizontal	cruzamento horizontal luz semáforo sinal sinaleira trânsito
🚦	semáforo vertical	cruzamento luz semáforo sinal sinaleira trânsito vertical
🚧	em construção	construção em construção símbolo símbolo para “em construção”
🚨	sirene	carro da polícia farol policial luz de viatura policial luz giratória sirene
🚩	bandeira triangular	bandeira informações localização poste triangular vermelha vermelho
🚪	porta	fechada porta
🚫	proibido	entrada não proibida proibido símbolo sinal
🚬	cigarro	cigarro é permitido fumar fumante fumar fumo símbolo símbolo para “É permitido fumar”
🚭	proibido fumar	cigarro fumar não é permitido fumar proibido símbolo
🚮	símbolo de lixeira	coloque o lixo no lixo lata lixeira lixo símbolo
🚯	proibido jogar lixo no chão	jogar lixo não não jogue lixo no chão proibido símbolo
🚰	água potável	água beber potável símbolo torneira
🚱	água não potável	água consumo imprópria não potável proibido seco sem
🚲	bicicleta	bicicleta bike veículo
🚳	proibido andar de bicicleta	bicicleta não permitidas proibido sem
🚴	ciclista	bicicleta bike ciclismo ciclista esporte pedalar
🚴‍♀	mulher ciclista	bicicleta bike ciclismo ciclista esporte garota guria menina mulher passeio pedalando pedalar
🚴‍♂	homem ciclista	bicicleta esporte homem homem ciclista passeio
🚴🏻	ciclista: pele clara	bicicleta bike ciclismo ciclista esporte pedalar pele clara
🚴🏻‍♀	mulher ciclista: pele clara	bicicleta bike ciclismo ciclista esporte garota guria menina mulher passeio pedalando pedalar pele clara
🚴🏻‍♂	homem ciclista: pele clara	bicicleta esporte homem homem ciclista passeio pele clara
🚴🏼	ciclista: pele morena clara	bicicleta bike ciclismo ciclista esporte pedalar pele morena clara
🚴🏼‍♀	mulher ciclista: pele morena clara	bicicleta bike ciclismo ciclista esporte garota guria menina mulher passeio pedalando pedalar pele morena clara
🚴🏼‍♂	homem ciclista: pele morena clara	bicicleta esporte homem homem ciclista passeio pele morena clara
🚴🏽	ciclista: pele morena	bicicleta bike ciclismo ciclista esporte pedalar pele morena
🚴🏽‍♀	mulher ciclista: pele morena	bicicleta bike ciclismo ciclista esporte garota guria menina mulher passeio pedalando pedalar pele morena
🚴🏽‍♂	homem ciclista: pele morena	bicicleta esporte homem homem ciclista passeio pele morena
🚴🏾	ciclista: pele morena escura	bicicleta bike ciclismo ciclista esporte pedalar pele morena escura
🚴🏾‍♀	mulher ciclista: pele morena escura	bicicleta bike ciclismo ciclista esporte garota guria menina mulher passeio pedalando pedalar pele morena escura
🚴🏾‍♂	homem ciclista: pele morena escura	bicicleta esporte homem homem ciclista passeio pele morena escura
🚴🏿	ciclista: pele escura	bicicleta bike ciclismo ciclista esporte pedalar pele escura
🚴🏿‍♀	mulher ciclista: pele escura	bicicleta bike ciclismo ciclista esporte garota guria menina mulher passeio pedalando pedalar pele escura
🚴🏿‍♂	homem ciclista: pele escura	bicicleta esporte homem homem ciclista passeio pele escura
🚵	pessoa fazendo mountain bike	bicicleta ciclismo ciclista esporte montanha mountain bike pedalando trilha
🚵‍♀	mulher fazendo mountain bike	bicicleta bike ciclista esporte garota guria menina montanha mountain mulher pedalar
🚵‍♂	homem fazendo mountain bike	bicicleta ciclista homem fazendo mountain bike mountain bike
🚵🏻	pessoa fazendo mountain bike: pele clara	bicicleta ciclismo ciclista esporte montanha mountain bike pedalando pele clara trilha
🚵🏻‍♀	mulher fazendo mountain bike: pele clara	bicicleta bike ciclista esporte garota guria menina montanha mountain mulher pedalar pele clara
🚵🏻‍♂	homem fazendo mountain bike: pele clara	bicicleta ciclista homem fazendo mountain bike mountain bike pele clara
🚵🏼	pessoa fazendo mountain bike: pele morena clara	bicicleta ciclismo ciclista esporte montanha mountain bike pedalando pele morena clara trilha
🚵🏼‍♀	mulher fazendo mountain bike: pele morena clara	bicicleta bike ciclista esporte garota guria menina montanha mountain mulher pedalar pele morena clara
🚵🏼‍♂	homem fazendo mountain bike: pele morena clara	bicicleta ciclista homem fazendo mountain bike mountain bike pele morena clara
🚵🏽	pessoa fazendo mountain bike: pele morena	bicicleta ciclismo ciclista esporte montanha mountain bike pedalando pele morena trilha
🚵🏽‍♀	mulher fazendo mountain bike: pele morena	bicicleta bike ciclista esporte garota guria menina montanha mountain mulher pedalar pele morena
🚵🏽‍♂	homem fazendo mountain bike: pele morena	bicicleta ciclista homem fazendo mountain bike mountain bike pele morena
🚵🏾	pessoa fazendo mountain bike: pele morena escura	bicicleta ciclismo ciclista esporte montanha mountain bike pedalando pele morena escura trilha
🚵🏾‍♀	mulher fazendo mountain bike: pele morena escura	bicicleta bike ciclista esporte garota guria menina montanha mountain mulher pedalar pele morena escura
🚵🏾‍♂	homem fazendo mountain bike: pele morena escura	bicicleta ciclista homem fazendo mountain bike mountain bike pele morena escura
🚵🏿	pessoa fazendo mountain bike: pele escura	bicicleta ciclismo ciclista esporte montanha mountain bike pedalando pele escura trilha
🚵🏿‍♀	mulher fazendo mountain bike: pele escura	bicicleta bike ciclista esporte garota guria menina montanha mountain mulher pedalar pele escura
🚵🏿‍♂	homem fazendo mountain bike: pele escura	bicicleta ciclista homem fazendo mountain bike mountain bike pele escura
🚶	pessoa andando	andar caminhada caminhar passo pedestre perambulando pessoa
🚶‍♀	mulher andando	andando andar caminhada caminhando caminhar mulher passeio pedestre perambulando
🚶‍♀‍➡	mulher andando: de frente para a direita	a andando andar caminhada caminhando caminhar de direita frente mulher para passeio pedestre perambulando
🚶‍♂	homem andando	andar caminhar homem andando homem caminhando
🚶‍♂‍➡	homem andando: de frente para a direita	a andar caminhar de direita frente homem andando homem caminhando para
🚶‍➡	pessoa andando: de frente para a direita	a andar caminhada caminhar de direita frente para passo pedestre perambulando pessoa
🚶🏻	pessoa andando: pele clara	andar caminhada caminhar passo pedestre pele clara perambulando pessoa
🚶🏻‍♀	mulher andando: pele clara	andando andar caminhada caminhando caminhar mulher passeio pedestre pele clara perambulando
🚶🏻‍♀‍➡	mulher andando: pele clara e de frente para a direita	a andando andar caminhada caminhando caminhar de direita frente mulher para passeio pedestre pele clara perambulando
🚶🏻‍♂	homem andando: pele clara	andar caminhar homem andando homem caminhando pele clara
🚶🏻‍♂‍➡	homem andando: pele clara e de frente para a direita	a andar caminhar de direita frente homem andando homem caminhando para pele clara
🚶🏻‍➡	pessoa andando: pele clara e de frente para a direita	a andar caminhada caminhar de direita frente para passo pedestre pele clara perambulando pessoa
🚶🏼	pessoa andando: pele morena clara	andar caminhada caminhar passo pedestre pele morena clara perambulando pessoa
🚶🏼‍♀	mulher andando: pele morena clara	andando andar caminhada caminhando caminhar mulher passeio pedestre pele morena clara perambulando
🚶🏼‍♀‍➡	mulher andando: pele morena clara e de frente para a direita	a andando andar caminhada caminhando caminhar de direita frente mulher para passeio pedestre pele morena clara perambulando
🚶🏼‍♂	homem andando: pele morena clara	andar caminhar homem andando homem caminhando pele morena clara
🚶🏼‍♂‍➡	homem andando: pele morena clara e de frente para a direita	a andar caminhar de direita frente homem andando homem caminhando para pele morena clara
🚶🏼‍➡	pessoa andando: pele morena clara e de frente para a direita	a andar caminhada caminhar de direita frente para passo pedestre pele morena clara perambulando pessoa
🚶🏽	pessoa andando: pele morena	andar caminhada caminhar passo pedestre pele morena perambulando pessoa
🚶🏽‍♀	mulher andando: pele morena	andando andar caminhada caminhando caminhar mulher passeio pedestre pele morena perambulando
🚶🏽‍♀‍➡	mulher andando: pele morena e de frente para a direita	a andando andar caminhada caminhando caminhar de direita frente mulher para passeio pedestre pele morena perambulando
🚶🏽‍♂	homem andando: pele morena	andar caminhar homem andando homem caminhando pele morena
🚶🏽‍♂‍➡	homem andando: pele morena e de frente para a direita	a andar caminhar de direita frente homem andando homem caminhando para pele morena
🚶🏽‍➡	pessoa andando: pele morena e de frente para a direita	a andar caminhada caminhar de direita frente para passo pedestre pele morena perambulando pessoa
🚶🏾	pessoa andando: pele morena escura	andar caminhada caminhar passo pedestre pele morena escura perambulando pessoa
🚶🏾‍♀	mulher andando: pele morena escura	andando andar caminhada caminhando caminhar mulher passeio pedestre pele morena escura perambulando
🚶🏾‍♀‍➡	mulher andando: pele morena escura e de frente para a direita	a andando andar caminhada caminhando caminhar de direita frente mulher para passeio pedestre pele morena escura perambulando
🚶🏾‍♂	homem andando: pele morena escura	andar caminhar homem andando homem caminhando pele morena escura
🚶🏾‍♂‍➡	homem andando: pele morena escura e de frente para a direita	a andar caminhar de direita frente homem andando homem caminhando para pele morena escura
🚶🏾‍➡	pessoa andando: pele morena escura e de frente para a direita	a andar caminhada caminhar de direita frente para passo pedestre pele morena escura perambulando pessoa
🚶🏿	pessoa andando: pele escura	andar caminhada caminhar passo pedestre pele escura perambulando pessoa
🚶🏿‍♀	mulher andando: pele escura	andando andar caminhada caminhando caminhar mulher passeio pedestre pele escura perambulando
🚶🏿‍♀‍➡	mulher andando: pele escura e de frente para a direita	a andando andar caminhada caminhando caminhar de direita frente mulher para passeio pedestre pele escura perambulando
🚶🏿‍♂	homem andando: pele escura	andar caminhar homem andando homem caminhando pele escura
🚶🏿‍♂‍➡	homem andando: pele escura e de frente para a direita	a andar caminhar de direita frente homem andando homem caminhando para pele escura
🚶🏿‍➡	pessoa andando: pele escura e de frente para a direita	a andar caminhada caminhar de direita frente para passo pedestre pele escura perambulando pessoa
🚷	proibida a passagem de pedestres	não passagem pedestre permitidos proibida proibido
🚸	crianças atravessando	atravessando criança crianças pedestre símbolo tráfego
🚹	banheiro masculino	banheiro homem lavatório masculino símbolo toalete wc
🚺	banheiro feminino	banheiro feminino lavabo lavatório mulher símbolo toalete wc
🚻	banheiro	banheiro lavabo sanitário símbolo toalete
🚼	símbolo de bebê	bebê fralda fraldário símbolo trocar
🚽	vaso sanitário	banheiro patente privada sanitário toalete vaso
🚾	WC	latrina lavabo privada toalete vaso sanitário WC
🚿	chuveiro	água banho chuveiro ducha
🛀	pessoa tomando banho	água banheira banho espuma pessoa
🛀🏻	pessoa tomando banho: pele clara	água banheira banho espuma pele clara pessoa
🛀🏼	pessoa tomando banho: pele morena clara	água banheira banho espuma pele morena clara pessoa
🛀🏽	pessoa tomando banho: pele morena	água banheira banho espuma pele morena pessoa
🛀🏾	pessoa tomando banho: pele morena escura	água banheira banho espuma pele morena escura pessoa
🛀🏿	pessoa tomando banho: pele escura	água banheira banho espuma pele escura pessoa
🛁	banheira	banheira banho
🛂	controle de passaportes	controle passaporte
🛃	alfândega	aduana aduaneira alfândega bens federal impostos receita
🛄	restituição de bagagem	aeroporto área bagagem bagagens esteira férias mala recolhimento restituição viagem
🛅	depósito de bagagem	bagagem depósito esquecida malas serviço
🛋	sofá e luminária	hotel lâmpada sofá sofá e luminária
🛌	pessoa deitada na cama	boa cama cochilo dormindo dormir hotel noite pessoa soneca sono
🛌🏻	pessoa deitada na cama: pele clara	boa cama cochilo dormindo dormir hotel noite pele clara pessoa soneca sono
🛌🏼	pessoa deitada na cama: pele morena clara	boa cama cochilo dormindo dormir hotel noite pele morena clara pessoa soneca sono
🛌🏽	pessoa deitada na cama: pele morena	boa cama cochilo dormindo dormir hotel noite pele morena pessoa soneca sono
🛌🏾	pessoa deitada na cama: pele morena escura	boa cama cochilo dormindo dormir hotel noite pele morena escura pessoa soneca sono
🛌🏿	pessoa deitada na cama: pele escura	boa cama cochilo dormindo dormir hotel noite pele escura pessoa soneca sono
🛍	sacolas de compras	compras presente sacolas shopping
🛎	sineta	hotel portaria sineta sino
🛏	cama	cama dormir hotel sono
🛐	local de culto	culto local de culto local sagrado oração religião reza
🛑	sinal de pare	pare sinal sinal de pare
🛒	carrinho de compras	carrinho compras mercado supermercado
🛕	templo hindu	hindu templo
🛖	cabana	abrigo cabana casa yurt
🛗	elevador	acessibilidade descer elevador elevar subir
🛘	deslizamento	avalanche desastre montanha perigo rochas terremoto
🛙	farol	esperança iluminação luz mar marítimo navegação orientação sinal
🛜	sem fio	banda larga computador conectividade internet ponto de acesso rede roteador sem fio smartphone wi-fi wifi wireless
🛝	escorregador	brincar brinquedo escorregador escorregar parque de diversões parquinho playground
🛞	roda	carro círculo direção girar pneu roda veículo volante
🛟	boia	boia colete flutuar guarda-vidas guardar nadar resgate salva salva-vidas segurança vidas
🛠	martelo e chave-inglesa	chave chave-inglesa ferramenta inglesa martelo
🛡	escudo	arma escudo
🛢	barril de óleo	barril lata latão óleo
🛣	estrada	caminho estrada viagem viajar
🛤	trilhos	trem trilhos
🛥	barco	barco lancha motor navio veículo
🛩	avião pequeno	aéreo avião jatinho jato pequeno veículo
🛫	avião decolando	avião decolar férias fui partindo partiu viagem viajando
🛬	avião aterrissando	aterrissagem aterrissando avião chegando pousando veículo voltando
🛰	satélite	antena espaço satélite
🛳	cruzeiro	barco cruzeiro embarcação navio passageiros veículo
🛴	patinete	brinquedo patinete
🛵	scooter	monareta motinho moto motoca scooter
🛶	canoa	barco canoa
🛷	trenó	neve tobogã trenó
🛸	disco voador	alienígena disco ET extra óvni terrestre voador
🛹	skate	rodinhas skate skatista
🛺	automóvel riquixá	automóvel riquixá autorriquixá tuk tuk
🛻	caminhonete	automóvel caçamba caminhão caminhonete carro picape pick-up pickup transporte veículo
🛼	patins de rodas	esporte patinação patins patins de rodas rodas roller
🟠	círculo laranja	círculo laranja
🟡	círculo amarelo	amarelo círculo
🟢	círculo verde	círculo verde
🟣	círculo roxo	círculo roxo
🟤	círculo marrom	círculo marrom
🟥	quadrado vermelho	quadrado vermelho
🟦	quadrado azul	anil azul quadrado
🟧	quadrado laranja	laranja quadrado
🟨	quadrado amarelo	amarelo quadrado
🟩	quadrado verde	quadrado verde
🟪	quadrado roxo	púrpura quadrado roxo
🟫	quadrado marrom	marrom quadrado
🟰	sinal de igual	conta iguais igual igualdade matemática resposta resultado sinal de igual
🤌	dedos comprimidos	beliscado coxinha dedos gesto de mão hã interrogação itália italiana mão maravilha o quê sarcástico
🤌🏻	dedos comprimidos: pele clara	beliscado coxinha dedos gesto de mão hã interrogação itália italiana mão maravilha o quê pele clara sarcástico
🤌🏼	dedos comprimidos: pele morena clara	beliscado coxinha dedos gesto de mão hã interrogação itália italiana mão maravilha o quê pele morena clara sarcástico
🤌🏽	dedos comprimidos: pele morena	beliscado coxinha dedos gesto de mão hã interrogação itália italiana mão maravilha o quê pele morena sarcástico
🤌🏾	dedos comprimidos: pele morena escura	beliscado coxinha dedos gesto de mão hã interrogação itália italiana mão maravilha o quê pele morena escura sarcástico
🤌🏿	dedos comprimidos: pele escura	beliscado coxinha dedos gesto de mão hã interrogação itália italiana mão maravilha o quê pele escura sarcástico
🤍	coração branco	branco coração s2
🤎	coração marrom	coração marrom s2
🤏	mão beliscando	beliscar mão pequena quantidade pequeno pouco pouquinho
🤏🏻	mão beliscando: pele clara	beliscar mão pele clara pequena quantidade pequeno pouco pouquinho
🤏🏼	mão beliscando: pele morena clara	beliscar mão pele morena clara pequena quantidade pequeno pouco pouquinho
🤏🏽	mão beliscando: pele morena	beliscar mão pele morena pequena quantidade pequeno pouco pouquinho
🤏🏾	mão beliscando: pele morena escura	beliscar mão pele morena escura pequena quantidade pequeno pouco pouquinho
🤏🏿	mão beliscando: pele escura	beliscar mão pele escura pequena quantidade pequeno pouco pouquinho
🤐	rosto com boca de zíper	boca fechada calada calado quieta quieto rosto rosto com boca de zíper segredo zíper
🤑	rosto com cifrões	avarenta caro cifrão dinheiro ganância grana rica riqueza
🤒	rosto com termômetro	de cama doente febre febril rosto rosto com termômetro termômetro
🤓	rosto de nerd	cdf esperto estudioso inteligência inteligente nerd óculos óculos de grau rosto de nerd sabe tudo sabe-tudo
🤔	rosto pensativo	curiosa curioso dúvida hmm ideia ideias mão no queixo pensando pensativa pensativo rosto
🤕	rosto com atadura na cabeça	acidentado doente ferimento machucado rosto rosto com atadura na cabeça rosto com curativos
🤖	rosto de robô	monstro robô robotizado rosto
🤗	rosto abraçando	abraço carinho feliz mãos abraçando rosto rosto abraçando rosto sorrindo
🤘	saudação do rock	chifres dedos mão metal rock saudação do rock
🤘🏻	saudação do rock: pele clara	chifres dedos mão metal pele clara rock saudação do rock
🤘🏼	saudação do rock: pele morena clara	chifres dedos mão metal pele morena clara rock saudação do rock
🤘🏽	saudação do rock: pele morena	chifres dedos mão metal pele morena rock saudação do rock
🤘🏾	saudação do rock: pele morena escura	chifres dedos mão metal pele morena escura rock saudação do rock
🤘🏿	saudação do rock: pele escura	chifres dedos mão metal pele escura rock saudação do rock
🤙	sinal "me liga"	legal ligar mão me liga
🤙🏻	sinal "me liga": pele clara	legal ligar mão me liga pele clara
🤙🏼	sinal "me liga": pele morena clara	legal ligar mão me liga pele morena clara
🤙🏽	sinal "me liga": pele morena	legal ligar mão me liga pele morena
🤙🏾	sinal "me liga": pele morena escura	legal ligar mão me liga pele morena escura
🤙🏿	sinal "me liga": pele escura	legal ligar mão me liga pele escura
🤚	dorso da mão levantado	dorso levantada levantado mão para tudo pare
🤚🏻	dorso da mão levantado: pele clara	dorso levantada levantado mão para tudo pare pele clara
🤚🏼	dorso da mão levantado: pele morena clara	dorso levantada levantado mão para tudo pare pele morena clara
🤚🏽	dorso da mão levantado: pele morena	dorso levantada levantado mão para tudo pare pele morena
🤚🏾	dorso da mão levantado: pele morena escura	dorso levantada levantado mão para tudo pare pele morena escura
🤚🏿	dorso da mão levantado: pele escura	dorso levantada levantado mão para tudo pare pele escura
🤛	punho esquerdo	esquerdo fechada mão punho soco
🤛🏻	punho esquerdo: pele clara	esquerdo fechada mão pele clara punho soco
🤛🏼	punho esquerdo: pele morena clara	esquerdo fechada mão pele morena clara punho soco
🤛🏽	punho esquerdo: pele morena	esquerdo fechada mão pele morena punho soco
🤛🏾	punho esquerdo: pele morena escura	esquerdo fechada mão pele morena escura punho soco
🤛🏿	punho esquerdo: pele escura	esquerdo fechada mão pele escura punho soco
🤜	punho direito	direito punho soco
🤜🏻	punho direito: pele clara	direito pele clara punho soco
🤜🏼	punho direito: pele morena clara	direito pele morena clara punho soco
🤜🏽	punho direito: pele morena	direito pele morena punho soco
🤜🏾	punho direito: pele morena escura	direito pele morena escura punho soco
🤜🏿	punho direito: pele escura	direito pele escura punho soco
🤝	aperto de mãos	aperto aperto de mãos combinado cumprimento mãos
🤝🏻	aperto de mãos: pele clara	aperto aperto de mãos combinado cumprimento mãos pele clara
🤝🏼	aperto de mãos: pele morena clara	aperto aperto de mãos combinado cumprimento mãos pele morena clara
🤝🏽	aperto de mãos: pele morena	aperto aperto de mãos combinado cumprimento mãos pele morena
🤝🏾	aperto de mãos: pele morena escura	aperto aperto de mãos combinado cumprimento mãos pele morena escura
🤝🏿	aperto de mãos: pele escura	aperto aperto de mãos combinado cumprimento mãos pele escura
🤞	dedos cruzados	boa sorte cruzados dedos mão sorte torcendo
🤞🏻	dedos cruzados: pele clara	boa sorte cruzados dedos mão pele clara sorte torcendo
🤞🏼	dedos cruzados: pele morena clara	boa sorte cruzados dedos mão pele morena clara sorte torcendo
🤞🏽	dedos cruzados: pele morena	boa sorte cruzados dedos mão pele morena sorte torcendo
🤞🏾	dedos cruzados: pele morena escura	boa sorte cruzados dedos mão pele morena escura sorte torcendo
🤞🏿	dedos cruzados: pele escura	boa sorte cruzados dedos mão pele escura sorte torcendo
🤟	gesto de "te amo"	amor gesto mão te amo
🤟🏻	gesto de "te amo": pele clara	amor gesto mão pele clara te amo
🤟🏼	gesto de "te amo": pele morena clara	amor gesto mão pele morena clara te amo
🤟🏽	gesto de "te amo": pele morena	amor gesto mão pele morena te amo
🤟🏾	gesto de "te amo": pele morena escura	amor gesto mão pele morena escura te amo
🤟🏿	gesto de "te amo": pele escura	amor gesto mão pele escura te amo
🤠	rosto com chapéu de caubói	cara cara de cauboi cauboi caubói cowboy rosto rosto com chapéu de caubói sertanejo vaqueiro
🤡	rosto de palhaço	cara circo engraçado palhaço piada rosto
🤢	rosto nauseado	doente enjoado enjoo náusea rosto nauseado vômito
🤣	rolando no chão de rir	chão choro engraçada feliz gargalhada haha kkk lágrimas rindo rir risada rolando
🤤	rosto babando	babando babar rosto salivando
🤥	rosto de mentiroso	mentindo mentira mentiroso nariz crescendo pinocchio pinóquio rosto de mentiroso
🤦	pessoa decepcionada	como assim decepção decepcionada decepcionado desapontamento descrença inacreditável meu deus não acredito não é possível pessoa pessoa dececionada
🤦‍♀	mulher decepcionada	como assim decepção decepcionada desapontamento inacreditável meu deus mulher não acredito não é possível
🤦‍♂	homem decepcionado	como assim decepção decepcionado desapontamento homem inacreditável meu deus não acredito não é possível
🤦🏻	pessoa decepcionada: pele clara	como assim decepção decepcionada decepcionado desapontamento descrença inacreditável meu deus não acredito não é possível pele clara pessoa pessoa dececionada
🤦🏻‍♀	mulher decepcionada: pele clara	como assim decepção decepcionada desapontamento inacreditável meu deus mulher não acredito não é possível pele clara
🤦🏻‍♂	homem decepcionado: pele clara	como assim decepção decepcionado desapontamento homem inacreditável meu deus não acredito não é possível pele clara
🤦🏼	pessoa decepcionada: pele morena clara	como assim decepção decepcionada decepcionado desapontamento descrença inacreditável meu deus não acredito não é possível pele morena clara pessoa pessoa dececionada
🤦🏼‍♀	mulher decepcionada: pele morena clara	como assim decepção decepcionada desapontamento inacreditável meu deus mulher não acredito não é possível pele morena clara
🤦🏼‍♂	homem decepcionado: pele morena clara	como assim decepção decepcionado desapontamento homem inacreditável meu deus não acredito não é possível pele morena clara
🤦🏽	pessoa decepcionada: pele morena	como assim decepção decepcionada decepcionado desapontamento descrença inacreditável meu deus não acredito não é possível pele morena pessoa pessoa dececionada
🤦🏽‍♀	mulher decepcionada: pele morena	como assim decepção decepcionada desapontamento inacreditável meu deus mulher não acredito não é possível pele morena
🤦🏽‍♂	homem decepcionado: pele morena	como assim decepção decepcionado desapontamento homem inacreditável meu deus não acredito não é possível pele morena
🤦🏾	pessoa decepcionada: pele morena escura	como assim decepção decepcionada decepcionado desapontamento descrença inacreditável meu deus não acredito não é possível pele morena escura pessoa pessoa dececionada
🤦🏾‍♀	mulher decepcionada: pele morena escura	como assim decepção decepcionada desapontamento inacreditável meu deus mulher não acredito não é possível pele morena escura
🤦🏾‍♂	homem decepcionado: pele morena escura	como assim decepção decepcionado desapontamento homem inacreditável meu deus não acredito não é possível pele morena escura
🤦🏿	pessoa decepcionada: pele escura	como assim decepção decepcionada decepcionado desapontamento descrença inacreditável meu deus não acredito não é possível pele escura pessoa pessoa dececionada
🤦🏿‍♀	mulher decepcionada: pele escura	como assim decepção decepcionada desapontamento inacreditável meu deus mulher não acredito não é possível pele escura
🤦🏿‍♂	homem decepcionado: pele escura	como assim decepção decepcionado desapontamento homem inacreditável meu deus não acredito não é possível pele escura
🤧	rosto espirrando	de cama doente espirrando espirro gripado resfriado rosto espirrando
🤨	rosto com sobrancelha levantada	cética ceticismo cético confusa confuso desconfiada desconfiado desconfiança rosto com sobrancelha levantada
🤩	rosto com olhar maravilhado	estrela gargalhando olhos rosto rosto com olhar maravilhado super animada super animado super feliz superanimada superanimado superfeliz
🤪	rosto bizarro	cara de maluco doida doido excêntrico grande louca louco olhar de maluco olho pequeno rosto bizarro
🤫	rosto fazendo sinal de silêncio	faça silêncio fica quieta quieta quieto rosto fazendo sinal de silêncio silêncio
🤬	rosto com símbolos na boca	boca censurado fala mal rosto rude símbolos xingando
🤭	rosto com a mão sobre a boca	hehe ops risadinha risonho rosto com a mão sobre a boca sorriso envergonhado vergonha
🤮	rosto vomitando	doente nojenta nojento nojo rosto vomitando vomitando vômito
🤯	cabeça explodindo	cabeça chocada chocado chocante choque explodindo incrível perplexo surpreendente surpresa surpreso
🤰	grávida	estou grávida grávida gravidez mulher
🤰🏻	grávida: pele clara	estou grávida grávida gravidez mulher pele clara
🤰🏼	grávida: pele morena clara	estou grávida grávida gravidez mulher pele morena clara
🤰🏽	grávida: pele morena	estou grávida grávida gravidez mulher pele morena
🤰🏾	grávida: pele morena escura	estou grávida grávida gravidez mulher pele morena escura
🤰🏿	grávida: pele escura	estou grávida grávida gravidez mulher pele escura
🤱	amamentando	amamentação bebê leite mãe materno neném
🤱🏻	amamentando: pele clara	amamentação bebê leite mãe materno neném pele clara
🤱🏼	amamentando: pele morena clara	amamentação bebê leite mãe materno neném pele morena clara
🤱🏽	amamentando: pele morena	amamentação bebê leite mãe materno neném pele morena
🤱🏾	amamentando: pele morena escura	amamentação bebê leite mãe materno neném pele morena escura
🤱🏿	amamentando: pele escura	amamentação bebê leite mãe materno neném pele escura
🤲	palmas unidas para cima	cima devoção juntas oração palmas unidas
🤲🏻	palmas unidas para cima: pele clara	cima devoção juntas oração palmas pele clara unidas
🤲🏼	palmas unidas para cima: pele morena clara	cima devoção juntas oração palmas pele morena clara unidas
🤲🏽	palmas unidas para cima: pele morena	cima devoção juntas oração palmas pele morena unidas
🤲🏾	palmas unidas para cima: pele morena escura	cima devoção juntas oração palmas pele morena escura unidas
🤲🏿	palmas unidas para cima: pele escura	cima devoção juntas oração palmas pele escura unidas
🤳	selfie	camera câmera celular foto selfie smartphone
🤳🏻	selfie: pele clara	camera câmera celular foto pele clara selfie smartphone
🤳🏼	selfie: pele morena clara	camera câmera celular foto pele morena clara selfie smartphone
🤳🏽	selfie: pele morena	camera câmera celular foto pele morena selfie smartphone
🤳🏾	selfie: pele morena escura	camera câmera celular foto pele morena escura selfie smartphone
🤳🏿	selfie: pele escura	camera câmera celular foto pele escura selfie smartphone
🤴	príncipe	príncipe Realeza rei
🤴🏻	príncipe: pele clara	pele clara príncipe Realeza rei
🤴🏼	príncipe: pele morena clara	pele morena clara príncipe Realeza rei
🤴🏽	príncipe: pele morena	pele morena príncipe Realeza rei
🤴🏾	príncipe: pele morena escura	pele morena escura príncipe Realeza rei
🤴🏿	príncipe: pele escura	pele escura príncipe Realeza rei
🤵	pessoa de smoking	festa gala homem homem de smoking noivo pessoa de smoking smoking
🤵‍♀	mulher de smoking	mulher mulher de smoking smoking
🤵‍♂	homem de smoking	homem homem de smoking smoking
🤵🏻	pessoa de smoking: pele clara	festa gala homem homem de smoking noivo pele clara pessoa de smoking smoking
🤵🏻‍♀	mulher de smoking: pele clara	mulher mulher de smoking pele clara smoking
🤵🏻‍♂	homem de smoking: pele clara	homem homem de smoking pele clara smoking
🤵🏼	pessoa de smoking: pele morena clara	festa gala homem homem de smoking noivo pele morena clara pessoa de smoking smoking
🤵🏼‍♀	mulher de smoking: pele morena clara	mulher mulher de smoking pele morena clara smoking
🤵🏼‍♂	homem de smoking: pele morena clara	homem homem de smoking pele morena clara smoking
🤵🏽	pessoa de smoking: pele morena	festa gala homem homem de smoking noivo pele morena pessoa de smoking smoking
🤵🏽‍♀	mulher de smoking: pele morena	mulher mulher de smoking pele morena smoking
🤵🏽‍♂	homem de smoking: pele morena	homem homem de smoking pele morena smoking
🤵🏾	pessoa de smoking: pele morena escura	festa gala homem homem de smoking noivo pele morena escura pessoa de smoking smoking
🤵🏾‍♀	mulher de smoking: pele morena escura	mulher mulher de smoking pele morena escura smoking
🤵🏾‍♂	homem de smoking: pele morena escura	homem homem de smoking pele morena escura smoking
🤵🏿	pessoa de smoking: pele escura	festa gala homem homem de smoking noivo pele escura pessoa de smoking smoking
🤵🏿‍♀	mulher de smoking: pele escura	mulher mulher de smoking pele escura smoking
🤵🏿‍♂	homem de smoking: pele escura	homem homem de smoking pele escura smoking
🤶	Mamãe Noel	comemoração mamãe Natal noel vovó
🤶🏻	Mamãe Noel: pele clara	comemoração mamãe Natal noel pele clara vovó
🤶🏼	Mamãe Noel: pele morena clara	comemoração mamãe Natal noel pele morena clara vovó
🤶🏽	Mamãe Noel: pele morena	comemoração mamãe Natal noel pele morena vovó
🤶🏾	Mamãe Noel: pele morena escura	comemoração mamãe Natal noel pele morena escura vovó
🤶🏿	Mamãe Noel: pele escura	comemoração mamãe Natal noel pele escura vovó
🤷	pessoa dando de ombros	dar de ombros dúvida ignorância indiferença não sei ombros pessoa pessoa dando de ombros quem sabe sei lá tanto faz
🤷‍♀	mulher dando de ombros	dar de ombros dúvida garota indiferença menina mulher mulher dando de ombros não sei quem sabe sei lá tanto faz
🤷‍♂	homem dando de ombros	dar de ombros dúvida homem homem dando de ombros indiferença menino não sei quem sabe sei lá tanto faz
🤷🏻	pessoa dando de ombros: pele clara	dar de ombros dúvida ignorância indiferença não sei ombros pele clara pessoa pessoa dando de ombros quem sabe sei lá tanto faz
🤷🏻‍♀	mulher dando de ombros: pele clara	dar de ombros dúvida garota indiferença menina mulher mulher dando de ombros não sei pele clara quem sabe sei lá tanto faz
🤷🏻‍♂	homem dando de ombros: pele clara	dar de ombros dúvida homem homem dando de ombros indiferença menino não sei pele clara quem sabe sei lá tanto faz
🤷🏼	pessoa dando de ombros: pele morena clara	dar de ombros dúvida ignorância indiferença não sei ombros pele morena clara pessoa pessoa dando de ombros quem sabe sei lá tanto faz
🤷🏼‍♀	mulher dando de ombros: pele morena clara	dar de ombros dúvida garota indiferença menina mulher mulher dando de ombros não sei pele morena clara quem sabe sei lá tanto faz
🤷🏼‍♂	homem dando de ombros: pele morena clara	dar de ombros dúvida homem homem dando de ombros indiferença menino não sei pele morena clara quem sabe sei lá tanto faz
🤷🏽	pessoa dando de ombros: pele morena	dar de ombros dúvida ignorância indiferença não sei ombros pele morena pessoa pessoa dando de ombros quem sabe sei lá tanto faz
🤷🏽‍♀	mulher dando de ombros: pele morena	dar de ombros dúvida garota indiferença menina mulher mulher dando de ombros não sei pele morena quem sabe sei lá tanto faz
🤷🏽‍♂	homem dando de ombros: pele morena	dar de ombros dúvida homem homem dando de ombros indiferença menino não sei pele morena quem sabe sei lá tanto faz
🤷🏾	pessoa dando de ombros: pele morena escura	dar de ombros dúvida ignorância indiferença não sei ombros pele morena escura pessoa pessoa dando de ombros quem sabe sei lá tanto faz
🤷🏾‍♀	mulher dando de ombros: pele morena escura	dar de ombros dúvida garota indiferença menina mulher mulher dando de ombros não sei pele morena escura quem sabe sei lá tanto faz
🤷🏾‍♂	homem dando de ombros: pele morena escura	dar de ombros dúvida homem homem dando de ombros indiferença menino não sei pele morena escura quem sabe sei lá tanto faz
🤷🏿	pessoa dando de ombros: pele escura	dar de ombros dúvida ignorância indiferença não sei ombros pele escura pessoa pessoa dando de ombros quem sabe sei lá tanto faz
🤷🏿‍♀	mulher dando de ombros: pele escura	dar de ombros dúvida garota indiferença menina mulher mulher dando de ombros não sei pele escura quem sabe sei lá tanto faz
🤷🏿‍♂	homem dando de ombros: pele escura	dar de ombros dúvida homem homem dando de ombros indiferença menino não sei pele escura quem sabe sei lá tanto faz
🤸	pessoa fazendo estrela	animada animado esporte estrela estrelinha feliz ginasta ginástica pessoa
🤸‍♀	mulher fazendo estrela	animada esporte estrela feliz ginasta ginástica menina mulher virar
🤸‍♂	homem fazendo estrela	animado esporte estrela estrelinha feliz ginástica homem menino virar
🤸🏻	pessoa fazendo estrela: pele clara	animada animado esporte estrela estrelinha feliz ginasta ginástica pele clara pessoa
🤸🏻‍♀	mulher fazendo estrela: pele clara	animada esporte estrela feliz ginasta ginástica menina mulher pele clara virar
🤸🏻‍♂	homem fazendo estrela: pele clara	animado esporte estrela estrelinha feliz ginástica homem menino pele clara virar
🤸🏼	pessoa fazendo estrela: pele morena clara	animada animado esporte estrela estrelinha feliz ginasta ginástica pele morena clara pessoa
🤸🏼‍♀	mulher fazendo estrela: pele morena clara	animada esporte estrela feliz ginasta ginástica menina mulher pele morena clara virar
🤸🏼‍♂	homem fazendo estrela: pele morena clara	animado esporte estrela estrelinha feliz ginástica homem menino pele morena clara virar
🤸🏽	pessoa fazendo estrela: pele morena	animada animado esporte estrela estrelinha feliz ginasta ginástica pele morena pessoa
🤸🏽‍♀	mulher fazendo estrela: pele morena	animada esporte estrela feliz ginasta ginástica menina mulher pele morena virar
🤸🏽‍♂	homem fazendo estrela: pele morena	animado esporte estrela estrelinha feliz ginástica homem menino pele morena virar
🤸🏾	pessoa fazendo estrela: pele morena escura	animada animado esporte estrela estrelinha feliz ginasta ginástica pele morena escura pessoa
🤸🏾‍♀	mulher fazendo estrela: pele morena escura	animada esporte estrela feliz ginasta ginástica menina mulher pele morena escura virar
🤸🏾‍♂	homem fazendo estrela: pele morena escura	animado esporte estrela estrelinha feliz ginástica homem menino pele morena escura virar
🤸🏿	pessoa fazendo estrela: pele escura	animada animado esporte estrela estrelinha feliz ginasta ginástica pele escura pessoa
🤸🏿‍♀	mulher fazendo estrela: pele escura	animada esporte estrela feliz ginasta ginástica menina mulher pele escura virar
🤸🏿‍♂	homem fazendo estrela: pele escura	animado esporte estrela estrelinha feliz ginástica homem menino pele escura virar
🤹	malabarista	equilíbrio habilidade malabares malabarismo multitarefa
🤹‍♀	mulher malabarista	equilíbrio habilidade malabarismo malabarista mulher multitarefa
🤹‍♂	homem malabarista	equilíbrio habilidade homem malabares malabarismo multitarefa
🤹🏻	malabarista: pele clara	equilíbrio habilidade malabares malabarismo multitarefa pele clara
🤹🏻‍♀	mulher malabarista: pele clara	equilíbrio habilidade malabarismo malabarista mulher multitarefa pele clara
🤹🏻‍♂	homem malabarista: pele clara	equilíbrio habilidade homem malabares malabarismo multitarefa pele clara
🤹🏼	malabarista: pele morena clara	equilíbrio habilidade malabares malabarismo multitarefa pele morena clara
🤹🏼‍♀	mulher malabarista: pele morena clara	equilíbrio habilidade malabarismo malabarista mulher multitarefa pele morena clara
🤹🏼‍♂	homem malabarista: pele morena clara	equilíbrio habilidade homem malabares malabarismo multitarefa pele morena clara
🤹🏽	malabarista: pele morena	equilíbrio habilidade malabares malabarismo multitarefa pele morena
🤹🏽‍♀	mulher malabarista: pele morena	equilíbrio habilidade malabarismo malabarista mulher multitarefa pele morena
🤹🏽‍♂	homem malabarista: pele morena	equilíbrio habilidade homem malabares malabarismo multitarefa pele morena
🤹🏾	malabarista: pele morena escura	equilíbrio habilidade malabares malabarismo multitarefa pele morena escura
🤹🏾‍♀	mulher malabarista: pele morena escura	equilíbrio habilidade malabarismo malabarista mulher multitarefa pele morena escura
🤹🏾‍♂	homem malabarista: pele morena escura	equilíbrio habilidade homem malabares malabarismo multitarefa pele morena escura
🤹🏿	malabarista: pele escura	equilíbrio habilidade malabares malabarismo multitarefa pele escura
🤹🏿‍♀	mulher malabarista: pele escura	equilíbrio habilidade malabarismo malabarista mulher multitarefa pele escura
🤹🏿‍♂	homem malabarista: pele escura	equilíbrio habilidade homem malabares malabarismo multitarefa pele escura
🤺	esgrimista	esgrima esgrimista espada esporte pessoa
🤼	pessoas lutando	combate esporte greco-romana livre luta lutador pessoa torneio
🤼‍♀	mulheres lutando	combate esporte greco-romana livre luta lutadora mulher torneio
🤼‍♂	homens lutando	combate esporte greco-romana homem livre luta lutador torneio
🤼🏻	pessoas lutando: pele clara	combate esporte greco-romana livre luta lutador pele clara pessoa torneio
🤼🏻‍♀	mulheres lutando: pele clara	combate esporte greco-romana livre luta lutadora mulher pele clara torneio
🤼🏻‍♂	homens lutando: pele clara	combate esporte greco-romana homem livre luta lutador pele clara torneio
🤼🏼	pessoas lutando: pele morena clara	combate esporte greco-romana livre luta lutador pele morena clara pessoa torneio
🤼🏼‍♀	mulheres lutando: pele morena clara	combate esporte greco-romana livre luta lutadora mulher pele morena clara torneio
🤼🏼‍♂	homens lutando: pele morena clara	combate esporte greco-romana homem livre luta lutador pele morena clara torneio
🤼🏽	pessoas lutando: pele morena	combate esporte greco-romana livre luta lutador pele morena pessoa torneio
🤼🏽‍♀	mulheres lutando: pele morena	combate esporte greco-romana livre luta lutadora mulher pele morena torneio
🤼🏽‍♂	homens lutando: pele morena	combate esporte greco-romana homem livre luta lutador pele morena torneio
🤼🏾	pessoas lutando: pele morena escura	combate esporte greco-romana livre luta lutador pele morena escura pessoa torneio
🤼🏾‍♀	mulheres lutando: pele morena escura	combate esporte greco-romana livre luta lutadora mulher pele morena escura torneio
🤼🏾‍♂	homens lutando: pele morena escura	combate esporte greco-romana homem livre luta lutador pele morena escura torneio
🤼🏿	pessoas lutando: pele escura	combate esporte greco-romana livre luta lutador pele escura pessoa torneio
🤼🏿‍♀	mulheres lutando: pele escura	combate esporte greco-romana livre luta lutadora mulher pele escura torneio
🤼🏿‍♂	homens lutando: pele escura	combate esporte greco-romana homem livre luta lutador pele escura torneio
🤽	pessoa jogando polo aquático	aquático competição esporte pessoa piscina polo
🤽‍♀	mulher jogando polo aquático	aquático esporte jogadora menina mulher piscina polo
🤽‍♂	homem jogando polo aquático	aquático esporte homem jogador jogando piscina polo
🤽🏻	pessoa jogando polo aquático: pele clara	aquático competição esporte pele clara pessoa piscina polo
🤽🏻‍♀	mulher jogando polo aquático: pele clara	aquático esporte jogadora menina mulher pele clara piscina polo
🤽🏻‍♂	homem jogando polo aquático: pele clara	aquático esporte homem jogador jogando pele clara piscina polo
🤽🏼	pessoa jogando polo aquático: pele morena clara	aquático competição esporte pele morena clara pessoa piscina polo
🤽🏼‍♀	mulher jogando polo aquático: pele morena clara	aquático esporte jogadora menina mulher pele morena clara piscina polo
🤽🏼‍♂	homem jogando polo aquático: pele morena clara	aquático esporte homem jogador jogando pele morena clara piscina polo
🤽🏽	pessoa jogando polo aquático: pele morena	aquático competição esporte pele morena pessoa piscina polo
🤽🏽‍♀	mulher jogando polo aquático: pele morena	aquático esporte jogadora menina mulher pele morena piscina polo
🤽🏽‍♂	homem jogando polo aquático: pele morena	aquático esporte homem jogador jogando pele morena piscina polo
🤽🏾	pessoa jogando polo aquático: pele morena escura	aquático competição esporte pele morena escura pessoa piscina polo
🤽🏾‍♀	mulher jogando polo aquático: pele morena escura	aquático esporte jogadora menina mulher pele morena escura piscina polo
🤽🏾‍♂	homem jogando polo aquático: pele morena escura	aquático esporte homem jogador jogando pele morena escura piscina polo
🤽🏿	pessoa jogando polo aquático: pele escura	aquático competição esporte pele escura pessoa piscina polo
🤽🏿‍♀	mulher jogando polo aquático: pele escura	aquático esporte jogadora menina mulher pele escura piscina polo
🤽🏿‍♂	homem jogando polo aquático: pele escura	aquático esporte homem jogador jogando pele escura piscina polo
🤾	handebol	atleta bola esporte gol handball handebol jogador passe pessoa
🤾‍♀	jogadora de handebol	bola esporte gol handball handebol jogadora jogando menina mulher passe quadra
🤾‍♂	jogador de handebol	bola esporte handball handebol homem jogador jogando menino quadra
🤾🏻	handebol: pele clara	atleta bola esporte gol handball handebol jogador passe pele clara pessoa
🤾🏻‍♀	jogadora de handebol: pele clara	bola esporte gol handball handebol jogadora jogando menina mulher passe pele clara quadra
🤾🏻‍♂	jogador de handebol: pele clara	bola esporte handball handebol homem jogador jogando menino pele clara quadra
🤾🏼	handebol: pele morena clara	atleta bola esporte gol handball handebol jogador passe pele morena clara pessoa
🤾🏼‍♀	jogadora de handebol: pele morena clara	bola esporte gol handball handebol jogadora jogando menina mulher passe pele morena clara quadra
🤾🏼‍♂	jogador de handebol: pele morena clara	bola esporte handball handebol homem jogador jogando menino pele morena clara quadra
🤾🏽	handebol: pele morena	atleta bola esporte gol handball handebol jogador passe pele morena pessoa
🤾🏽‍♀	jogadora de handebol: pele morena	bola esporte gol handball handebol jogadora jogando menina mulher passe pele morena quadra
🤾🏽‍♂	jogador de handebol: pele morena	bola esporte handball handebol homem jogador jogando menino pele morena quadra
🤾🏾	handebol: pele morena escura	atleta bola esporte gol handball handebol jogador passe pele morena escura pessoa
🤾🏾‍♀	jogadora de handebol: pele morena escura	bola esporte gol handball handebol jogadora jogando menina mulher passe pele morena escura quadra
🤾🏾‍♂	jogador de handebol: pele morena escura	bola esporte handball handebol homem jogador jogando menino pele morena escura quadra
🤾🏿	handebol: pele escura	atleta bola esporte gol handball handebol jogador passe pele escura pessoa
🤾🏿‍♀	jogadora de handebol: pele escura	bola esporte gol handball handebol jogadora jogando menina mulher passe pele escura quadra
🤾🏿‍♂	jogador de handebol: pele escura	bola esporte handball handebol homem jogador jogando menino pele escura quadra
🤿	máscara de mergulho	esnórquel máscara mergulhador mergulho scuba snorkel snorkeling
🥀	flor murcha	flor morrendo murcha murchando
🥁	tambor	baquetas música percussão tambor
🥂	taças brindando	brinde champagne champanhe comemoração taça taças brindando tim-tim
🥃	copo	bar bebida copo drink whisky
🥄	colher	colher talher
🥅	gol	esporte futebol gol goleira goleiro rede
🥇	medalha de ouro	1o. lugar 1º. lugar medalha ouro vitória
🥈	medalha de prata	2o. lugar 2º. lugar medalha prata segundo
🥉	medalha de bronze	3o. lugar 3º. lugar bronze medalha terceiro
🥊	luva de boxe	boxe esporte luta luva
🥋	quimono de artes marciais	artes esporte faixa judô karatê marciais preta quimono taekwondo uniforme
🥌	pedra de curling	curling jogo pedra
🥍	lacrosse	bastão bola esporte gol lacrosse raquete taco
🥎	softbol	bola esporte luva softball softbol
🥏	frisbee	disco esporte frisbee ultimate voador
🥐	croissant	café da manhã comida croissant fome pão
🥑	abacate	abacate comida fruta
🥒	pepino	comida fome legume pepino picles salada vegetal
🥓	bacon	bacon comida fome toucinho
🥔	batata	batata comida fome legume vegetal
🥕	cenoura	cenoura comida fome legume salada vegetal
🥖	baguete	baguete bisnaga comida pão pão francês
🥗	salada verde	comida fome restaurante salada verde
🥘	caçarola com comida	caçarola caçarola com comida comida fome paella panela rasa
🥙	pão recheado	comida kebab pão pão recheado recheio wrap
🥚	ovo	comida fome ovo
🥛	copo de leite	copo copo de leite leite
🥜	amendoim	amendoim comida
🥝	kiwi	comida fruta kiwi
🥞	panquecas	café da manhã comida crepes fome panquecas
🥟	bolinho asiático	asiático bolinho chinês dumpling empanada gyōza jiaozi massa pierogi potsticker
🥠	biscoito da sorte	biscoito chinês biscoito da fortuna biscoito da sorte profecia sorte
🥡	caixa para viagem	caixa para viagem caixinha para levar delivery marmita
🥢	hashi	comida japonesa hashi pauzinhos
🥣	tigela com colher	café da manhã cereal prato de sopa tigela com colher
🥤	copo com canudo	água canudo copo copo com canudo refrigerante suco
🥥	coco	coco fruta palmeira piña colada
🥦	brócolis	brócoli brócolis
🥧	torta	abóbora carne doce fatia fatia de torta fruta maçã padaria recheio salgado torta
🥨	pretzel	pão torcido pretzel
🥩	corte de carne	bife carne carne vermelha corte de carne costela de cordeiro costeleta costeleta de porco porco
🥪	sanduíche	pão pão de forma sanduíche
🥫	comida enlatada	comida enlatada lata
🥬	verdura	alface bok choy comida couve hambúrguer repolho repolho chinês salada verdura
🥭	manga	comida fruta manga tropical
🥮	bolo lunar	bolo da lua bolo lunar comida confeitaria festival festival chinês outono yuèbǐng
🥯	bagel	café da manhã chimia comida confeitaria pão rosca rosquinha
🥰	rosto sorridente com 3 corações	amando amei amo apaixonada coração crush paixão romance rosto sorridente te amo
🥱	rosto bocejando	bocejo cansada cansado com sono entediada entediado rosto bocejando sono zzz
🥲	rosto sorridente com lágrima	aliviada chorar contente emocionado felicidade feliz grata gratidão lágrima orgulhosa rir sorrir
🥳	rosto festivo	animação aniversário apito chapéu comemoração comemorar feliz aniversário festa língua de sogra parabéns rosto rosto festivo viva
🥴	rosto embriagado	alcoolizado bêbada bêbado boca ondulada embriagada embriagado intoxicado olhos tortos rosto tonta tonto
🥵	rosto fervendo de calor	calor febre febril insolação língua de fora ofegante quente rosto rosto fervendo de calor rosto vermelho suando suor
🥶	rosto gelado	abaixo de zero azul congelando congelei frio gelado gélido glacial rosto
🥷	ninja	assassino furtividade guerra habilidades luta lutador ninja oculto pessoa soldado
🥷🏻	ninja: pele clara	assassino furtividade guerra habilidades luta lutador ninja oculto pele clara pessoa soldado
🥷🏼	ninja: pele morena clara	assassino furtividade guerra habilidades luta lutador ninja oculto pele morena clara pessoa soldado
🥷🏽	ninja: pele morena	assassino furtividade guerra habilidades luta lutador ninja oculto pele morena pessoa soldado
🥷🏾	ninja: pele morena escura	assassino furtividade guerra habilidades luta lutador ninja oculto pele morena escura pessoa soldado
🥷🏿	ninja: pele escura	assassino furtividade guerra habilidades luta lutador ninja oculto pele escura pessoa soldado
🥸	rosto disfarçado	bigode disfarce espião incógnito nariz óculos pessoa rosto rosto disfarçado sobrancelha
🥹	rosto segurando as lágrimas	admiração alegria chorar com raiva emoção gratidão iti malia lágrimas orgulho por favor resistir tristeza
🥺	rosto implorando	implorando olhar de cachorrinho olhos grandes perdão por favor por que não pq não rosto triste
🥻	sari	Índia indiana roupa sari vestido
🥼	jaleco	cientista dr. experiência experimento jaleco médico roupa
🥽	óculos de proteção	mergulho natação óculos olhos proteção ski solda soldagem
🥾	bota de trekking	acampamento acampar bota bota de trekking caminhada marrom mochilão natureza sapato trilha
🥿	sapatilha	confortável sapatilha sapatilha de balé sapato sem fivela
🦀	caranguejo	animal animal marinho Câncer caranguejo signo de câncer zodíaco
🦁	rosto de leão	animal leão rosto rosto de leão zodíaco
🦂	escorpião	animal deserto escorpião inseto zodíaco
🦃	peru	animal ave peru peru de natal
🦄	rosto de unicórnio	animal rosto rosto de unicórnio unicórnio
🦅	águia	águia pássaro
🦆	pato	animal pássaro pato
🦇	morcego	animal morcego vampiro
🦈	tubarão	peixe tubarão
🦉	coruja	coruja pássaro sabedoria
🦊	rosto de raposa	animal bicho raposa rosto rosto de raposa
🦋	borboleta	beleza borboleta inseto
🦌	cervo	animal cervo veado
🦍	gorila	animal gorila macaco
🦎	lagartixa	animal lagartixa lagarto réptil
🦏	rinoceronte	animal rinoceronte
🦐	camarão	animal camarão comida crustáceo
🦑	lula	animal comida lula molusco
🦒	girafa	animal girafa
🦓	zebra	animal listra listras zebra
🦔	porco-espinho	animal espinhoso ouriço porco-espinho
🦕	saurópode	braquiosaurus braquiossauro brontossauro brontossuro dinossauro diplódoco diplodocus saurópode
🦖	tiranossauro rex	dinossauro t-rex T-Rex tiranossauro rex
🦗	grilo	gafanhoto grilo inseto
🦘	canguru	animal Austrália canguru filhote joey marsupial pula pulo salto
🦙	lhama	alpaca animal guanaco lã lhama vicunha
🦚	pavão	animal ave colorido orgulhoso pavão pavoa pomposo
🦛	hipopótamo	animal hipopótamo
🦜	papagaio	animal ave fala papagaio pássaro pirata repete
🦝	guaxinim	animal astuto curioso guaxinim travesso
🦞	lagosta	animal bisque caldo fruto do mar garras lagosta
🦟	mosquito	aedes aegypti amarela animal chicungunha dengue doença febre inseto malária mosquito pernilongo vírus zica
🦠	micróbio	ameba bactéria ciência micróbio vírus
🦡	texugo	animal incomodar ratel texugo texugo de mel
🦢	cisne	animal ave cisne pássaro patinho feio
🦣	mamute	animal extinto grande lanoso mamute pré-histórico presa
🦤	dodô	animal ave dodô extinto grande Maurício pássaro
🦥	preguiça	bicho-preguiça devagar lenta lentidão preguiça preguiçosa preguiçoso
🦦	lontra	brincalhona lontra pesca
🦧	orangotango	macaco orangotango primata
🦨	gambá	fedida fedido fedor gambá
🦩	flamingo	ave extravagante flamingo tropical
🦪	ostra	frutos do mar mar mergulho ostra pérola
🦫	castor	animal castor dentuço represa
🦬	bisão	animal bisão bisonte búfalo rebanho
🦭	foca	animal animal marinho foca leão marinho leão-marinho oceano
🦮	cão-guia	acessibilidade cachorro cadela cão cão-guia cega cego cegueira deficiência visual guia labrador
🦯	bengala para cegos	acessibilidade bengala cega cego cegueira deficiente visual
🦰	cabelo vermelho	cabelo vermelho ruivo
🦱	cabelo cacheado	afro cabelo cacheado encaracolado
🦲	careca	careca nenhum cabelo quimioterapia raspado sem cabelo
🦳	cabelo branco	branco cabelo grisalho velho
🦴	osso	cachorro esqueleto osso
🦵	perna	chute joelho membro pé perna perna dobrada
🦵🏻	perna: pele clara	chute joelho membro pé pele clara perna perna dobrada
🦵🏼	perna: pele morena clara	chute joelho membro pé pele morena clara perna perna dobrada
🦵🏽	perna: pele morena	chute joelho membro pé pele morena perna perna dobrada
🦵🏾	perna: pele morena escura	chute joelho membro pé pele morena escura perna perna dobrada
🦵🏿	perna: pele escura	chute joelho membro pé pele escura perna perna dobrada
🦶	pé	calcanhar chutar chute pé pisão pisar tornozelo
🦶🏻	pé: pele clara	calcanhar chutar chute pé pele clara pisão pisar tornozelo
🦶🏼	pé: pele morena clara	calcanhar chutar chute pé pele morena clara pisão pisar tornozelo
🦶🏽	pé: pele morena	calcanhar chutar chute pé pele morena pisão pisar tornozelo
🦶🏾	pé: pele morena escura	calcanhar chutar chute pé pele morena escura pisão pisar tornozelo
🦶🏿	pé: pele escura	calcanhar chutar chute pé pele escura pisão pisar tornozelo
🦷	dente	branco dente dentista
🦸	super-herói	bem boa bom herói heroína super-herói super-homem superman superpoder
🦸‍♀	super-heroína	boa herói heroína mulher super-heroína superpoder
🦸‍♂	homem super-herói	bom herói homem homem super-herói superpoder
🦸🏻	super-herói: pele clara	bem boa bom herói heroína pele clara super-herói super-homem superman superpoder
🦸🏻‍♀	super-heroína: pele clara	boa herói heroína mulher pele clara super-heroína superpoder
🦸🏻‍♂	homem super-herói: pele clara	bom herói homem homem super-herói pele clara superpoder
🦸🏼	super-herói: pele morena clara	bem boa bom herói heroína pele morena clara super-herói super-homem superman superpoder
🦸🏼‍♀	super-heroína: pele morena clara	boa herói heroína mulher pele morena clara super-heroína superpoder
🦸🏼‍♂	homem super-herói: pele morena clara	bom herói homem homem super-herói pele morena clara superpoder
🦸🏽	super-herói: pele morena	bem boa bom herói heroína pele morena super-herói super-homem superman superpoder
🦸🏽‍♀	super-heroína: pele morena	boa herói heroína mulher pele morena super-heroína superpoder
🦸🏽‍♂	homem super-herói: pele morena	bom herói homem homem super-herói pele morena superpoder
🦸🏾	super-herói: pele morena escura	bem boa bom herói heroína pele morena escura super-herói super-homem superman superpoder
🦸🏾‍♀	super-heroína: pele morena escura	boa herói heroína mulher pele morena escura super-heroína superpoder
🦸🏾‍♂	homem super-herói: pele morena escura	bom herói homem homem super-herói pele morena escura superpoder
🦸🏿	super-herói: pele escura	bem boa bom herói heroína pele escura super-herói super-homem superman superpoder
🦸🏿‍♀	super-heroína: pele escura	boa herói heroína mulher pele escura super-heroína superpoder
🦸🏿‍♂	homem super-herói: pele escura	bom herói homem homem super-herói pele escura superpoder
🦹	supervilão	bandido criminoso mal malvado mau superpoder supervilão vilão
🦹‍♀	supervilã	criminosa má mulher superpoder supervilã vilã
🦹‍♂	homem supervilão	criminoso homem homem supervilão mal superpoder vilão
🦹🏻	supervilão: pele clara	bandido criminoso mal malvado mau pele clara superpoder supervilão vilão
🦹🏻‍♀	supervilã: pele clara	criminosa má mulher pele clara superpoder supervilã vilã
🦹🏻‍♂	homem supervilão: pele clara	criminoso homem homem supervilão mal pele clara superpoder vilão
🦹🏼	supervilão: pele morena clara	bandido criminoso mal malvado mau pele morena clara superpoder supervilão vilão
🦹🏼‍♀	supervilã: pele morena clara	criminosa má mulher pele morena clara superpoder supervilã vilã
🦹🏼‍♂	homem supervilão: pele morena clara	criminoso homem homem supervilão mal pele morena clara superpoder vilão
🦹🏽	supervilão: pele morena	bandido criminoso mal malvado mau pele morena superpoder supervilão vilão
🦹🏽‍♀	supervilã: pele morena	criminosa má mulher pele morena superpoder supervilã vilã
🦹🏽‍♂	homem supervilão: pele morena	criminoso homem homem supervilão mal pele morena superpoder vilão
🦹🏾	supervilão: pele morena escura	bandido criminoso mal malvado mau pele morena escura superpoder supervilão vilão
🦹🏾‍♀	supervilã: pele morena escura	criminosa má mulher pele morena escura superpoder supervilã vilã
🦹🏾‍♂	homem supervilão: pele morena escura	criminoso homem homem supervilão mal pele morena escura superpoder vilão
🦹🏿	supervilão: pele escura	bandido criminoso mal malvado mau pele escura superpoder supervilão vilão
🦹🏿‍♀	supervilã: pele escura	criminosa má mulher pele escura superpoder supervilã vilã
🦹🏿‍♂	homem supervilão: pele escura	criminoso homem homem supervilão mal pele escura superpoder vilão
🦺	colete salva-vidas	colete emergência refletivo salva-vidas segurança
🦻	ouvido com aparelho auditivo	acessibilidade aparelho auditivo deficiência auditiva ouvido com aparelho auditivo surda surdo
🦻🏻	ouvido com aparelho auditivo: pele clara	acessibilidade aparelho auditivo deficiência auditiva ouvido com aparelho auditivo pele clara surda surdo
🦻🏼	ouvido com aparelho auditivo: pele morena clara	acessibilidade aparelho auditivo deficiência auditiva ouvido com aparelho auditivo pele morena clara surda surdo
🦻🏽	ouvido com aparelho auditivo: pele morena	acessibilidade aparelho auditivo deficiência auditiva ouvido com aparelho auditivo pele morena surda surdo
🦻🏾	ouvido com aparelho auditivo: pele morena escura	acessibilidade aparelho auditivo deficiência auditiva ouvido com aparelho auditivo pele morena escura surda surdo
🦻🏿	ouvido com aparelho auditivo: pele escura	acessibilidade aparelho auditivo deficiência auditiva ouvido com aparelho auditivo pele escura surda surdo
🦼	cadeira de rodas motorizada	acessibilidade cadeira de rodas motorizada
🦽	cadeira de rodas manual	acessibilidade cadeira de rodas cadeira de rodas manual
🦾	braço mecânico	acessibilidade braço mecânico prótese
🦿	perna mecânica	acessibilidade perna mecânica prótese
🧀	queijo	comida fome queijo queijo suíço
🧁	cupcake	açúcar bolinho bolo comida confeitaria confeito cupcake doce sobremesa torta
🧂	sal	comida condimento sabor sal saleiro salgado
🧃	suco de caixa	caixa de suco caixinha de suco suco suco de caixa suquinho
🧄	alho	alho tempero
🧅	cebola	cebola tempero
🧆	falafel	almôndega falafel grão de bico
🧇	waffle	doce gofre wafel waffle wafle
🧈	manteiga	laticínio manteiga margarina
🧉	mate	bebida chimarrão cuia de chimarrão mate tereré
🧊	cubo de gelo	cubo de gelo gelado gelo iceberg
🧋	chá perolado	bebida bolha bubble tea chá chá perolado comida leite pérola pobá
🧌	troll	conto fadas fantasia gigante monstro ogro troll
🧍	pessoa em pé	de pé pessoa em pé
🧍‍♀	mulher em pé	em pé mulher mulher em pé
🧍‍♂	homem em pé	em pé homem homem em pé
🧍🏻	pessoa em pé: pele clara	de pé pele clara pessoa em pé
🧍🏻‍♀	mulher em pé: pele clara	em pé mulher mulher em pé pele clara
🧍🏻‍♂	homem em pé: pele clara	em pé homem homem em pé pele clara
🧍🏼	pessoa em pé: pele morena clara	de pé pele morena clara pessoa em pé
🧍🏼‍♀	mulher em pé: pele morena clara	em pé mulher mulher em pé pele morena clara
🧍🏼‍♂	homem em pé: pele morena clara	em pé homem homem em pé pele morena clara
🧍🏽	pessoa em pé: pele morena	de pé pele morena pessoa em pé
🧍🏽‍♀	mulher em pé: pele morena	em pé mulher mulher em pé pele morena
🧍🏽‍♂	homem em pé: pele morena	em pé homem homem em pé pele morena
🧍🏾	pessoa em pé: pele morena escura	de pé pele morena escura pessoa em pé
🧍🏾‍♀	mulher em pé: pele morena escura	em pé mulher mulher em pé pele morena escura
🧍🏾‍♂	homem em pé: pele morena escura	em pé homem homem em pé pele morena escura
🧍🏿	pessoa em pé: pele escura	de pé pele escura pessoa em pé
🧍🏿‍♀	mulher em pé: pele escura	em pé mulher mulher em pé pele escura
🧍🏿‍♂	homem em pé: pele escura	em pé homem homem em pé pele escura
🧎	pessoa ajoelhando	ajoelhado ajoelhar joelhos pedir pessoa por favor
🧎‍♀	mulher ajoelhando	ajoelhada mulher mulher ajoelhando
🧎‍♀‍➡	mulher ajoelhando: de frente para a direita	a ajoelhada de direita frente mulher mulher ajoelhando para
🧎‍♂	homem ajoelhando	ajoelhado homem homem ajoelhando
🧎‍♂‍➡	homem ajoelhando: de frente para a direita	a ajoelhado de direita frente homem homem ajoelhando para
🧎‍➡	pessoa ajoelhando: de frente para a direita	a ajoelhado ajoelhar de direita frente joelhos para pedir pessoa por favor
🧎🏻	pessoa ajoelhando: pele clara	ajoelhado ajoelhar joelhos pedir pele clara pessoa por favor
🧎🏻‍♀	mulher ajoelhando: pele clara	ajoelhada mulher mulher ajoelhando pele clara
🧎🏻‍♀‍➡	mulher ajoelhando: pele clara e de frente para a direita	a ajoelhada de direita frente mulher mulher ajoelhando para pele clara
🧎🏻‍♂	homem ajoelhando: pele clara	ajoelhado homem homem ajoelhando pele clara
🧎🏻‍♂‍➡	homem ajoelhando: pele clara e de frente para a direita	a ajoelhado de direita frente homem homem ajoelhando para pele clara
🧎🏻‍➡	pessoa ajoelhando: pele clara e de frente para a direita	a ajoelhado ajoelhar de direita frente joelhos para pedir pele clara pessoa por favor
🧎🏼	pessoa ajoelhando: pele morena clara	ajoelhado ajoelhar joelhos pedir pele morena clara pessoa por favor
🧎🏼‍♀	mulher ajoelhando: pele morena clara	ajoelhada mulher mulher ajoelhando pele morena clara
🧎🏼‍♀‍➡	mulher ajoelhando: pele morena clara e de frente para a direita	a ajoelhada de direita frente mulher mulher ajoelhando para pele morena clara
🧎🏼‍♂	homem ajoelhando: pele morena clara	ajoelhado homem homem ajoelhando pele morena clara
🧎🏼‍♂‍➡	homem ajoelhando: pele morena clara e de frente para a direita	a ajoelhado de direita frente homem homem ajoelhando para pele morena clara
🧎🏼‍➡	pessoa ajoelhando: pele morena clara e de frente para a direita	a ajoelhado ajoelhar de direita frente joelhos para pedir pele morena clara pessoa por favor
🧎🏽	pessoa ajoelhando: pele morena	ajoelhado ajoelhar joelhos pedir pele morena pessoa por favor
🧎🏽‍♀	mulher ajoelhando: pele morena	ajoelhada mulher mulher ajoelhando pele morena
🧎🏽‍♀‍➡	mulher ajoelhando: pele morena e de frente para a direita	a ajoelhada de direita frente mulher mulher ajoelhando para pele morena
🧎🏽‍♂	homem ajoelhando: pele morena	ajoelhado homem homem ajoelhando pele morena
🧎🏽‍♂‍➡	homem ajoelhando: pele morena e de frente para a direita	a ajoelhado de direita frente homem homem ajoelhando para pele morena
🧎🏽‍➡	pessoa ajoelhando: pele morena e de frente para a direita	a ajoelhado ajoelhar de direita frente joelhos para pedir pele morena pessoa por favor
🧎🏾	pessoa ajoelhando: pele morena escura	ajoelhado ajoelhar joelhos pedir pele morena escura pessoa por favor
🧎🏾‍♀	mulher ajoelhando: pele morena escura	ajoelhada mulher mulher ajoelhando pele morena escura
🧎🏾‍♀‍➡	mulher ajoelhando: pele morena escura e de frente para a direita	a ajoelhada de direita frente mulher mulher ajoelhando para pele morena escura
🧎🏾‍♂	homem ajoelhando: pele morena escura	ajoelhado homem homem ajoelhando pele morena escura
🧎🏾‍♂‍➡	homem ajoelhando: pele morena escura e de frente para a direita	a ajoelhado de direita frente homem homem ajoelhando para pele morena escura
🧎🏾‍➡	pessoa ajoelhando: pele morena escura e de frente para a direita	a ajoelhado ajoelhar de direita frente joelhos para pedir pele morena escura pessoa por favor
🧎🏿	pessoa ajoelhando: pele escura	ajoelhado ajoelhar joelhos pedir pele escura pessoa por favor
🧎🏿‍♀	mulher ajoelhando: pele escura	ajoelhada mulher mulher ajoelhando pele escura
🧎🏿‍♀‍➡	mulher ajoelhando: pele escura e de frente para a direita	a ajoelhada de direita frente mulher mulher ajoelhando para pele escura
🧎🏿‍♂	homem ajoelhando: pele escura	ajoelhado homem homem ajoelhando pele escura
🧎🏿‍♂‍➡	homem ajoelhando: pele escura e de frente para a direita	a ajoelhado de direita frente homem homem ajoelhando para pele escura
🧎🏿‍➡	pessoa ajoelhando: pele escura e de frente para a direita	a ajoelhado ajoelhar de direita frente joelhos para pedir pele escura pessoa por favor
🧏	pessoa surda	acessibilidade audição orelha pessoa surda surda surdo surdos
🧏‍♀	mulher surda	mulher surda
🧏‍♂	homem surdo	homem surdo
🧏🏻	pessoa surda: pele clara	acessibilidade audição orelha pele clara pessoa surda surda surdo surdos
🧏🏻‍♀	mulher surda: pele clara	mulher pele clara surda
🧏🏻‍♂	homem surdo: pele clara	homem pele clara surdo
🧏🏼	pessoa surda: pele morena clara	acessibilidade audição orelha pele morena clara pessoa surda surda surdo surdos
🧏🏼‍♀	mulher surda: pele morena clara	mulher pele morena clara surda
🧏🏼‍♂	homem surdo: pele morena clara	homem pele morena clara surdo
🧏🏽	pessoa surda: pele morena	acessibilidade audição orelha pele morena pessoa surda surda surdo surdos
🧏🏽‍♀	mulher surda: pele morena	mulher pele morena surda
🧏🏽‍♂	homem surdo: pele morena	homem pele morena surdo
🧏🏾	pessoa surda: pele morena escura	acessibilidade audição orelha pele morena escura pessoa surda surda surdo surdos
🧏🏾‍♀	mulher surda: pele morena escura	mulher pele morena escura surda
🧏🏾‍♂	homem surdo: pele morena escura	homem pele morena escura surdo
🧏🏿	pessoa surda: pele escura	acessibilidade audição orelha pele escura pessoa surda surda surdo surdos
🧏🏿‍♀	mulher surda: pele escura	mulher pele escura surda
🧏🏿‍♂	homem surdo: pele escura	homem pele escura surdo
🧐	rosto com monóculo	conservador rosto com monóculo
🧑	pessoa	adulta adulto pessoa
🧑‍⚕	profissional de saúde	cuidados de saúde enfermeira médico profissional de saúde terapeuta
🧑‍⚖	juiz no tribunal	balança juiz juiz no tribunal
🧑‍✈	piloto	avião piloto
🧑‍🌾	agricultor	agricultor jardineiro rancheiro
🧑‍🍳	chef de cozinha	chef chef de cozinha cozinheiro
🧑‍🍼	pessoa alimentando bebê	alimentando amamentação amamentar bebê homem mãe mulher neném pai pessoa recém-nascido
🧑‍🎄	noel	chapéu feliz festas gorro mamãe natal Noel pessoa
🧑‍🎓	aluno	aluno estudante graduando
🧑‍🎤	cantor	ator cantor entretenimento estrela rock
🧑‍🎨	artista	artista paleta
🧑‍🏫	professora na escola	instrutora professora professora na escola
🧑‍🏭	funcionário de fábrica	fábrica funcionário de fábrica industrial montagem trabalhador
🧑‍💻	programador	desenvolvedor inventor programador software tecnólogo
🧑‍💼	trabalhador de escritório	arquiteto colarinho branco gerente negócios trabalhador de escritório
🧑‍🔧	mecânico trabalhando	eletricista encanador mecânico mecânico trabalhando prestador de serviço
🧑‍🔬	cientista	biólogo cientista engenheiro físico químico
🧑‍🚀	astronauta	astronauta foguete
🧑‍🚒	bombeiro	bombeiro caminhão de bombeiros
🧑‍🤝‍🧑	pessoas de mãos dadas	amigos casal dadas gêmeos mãos parceiros parceria pessoa
🧑‍🦯	pessoa com bengala para cego	acessibilidade cego pessoa com bengala para cego
🧑‍🦯‍➡	pessoa com bengala para cego: de frente para a direita	a acessibilidade cego de direita frente para pessoa com bengala para cego
🧑‍🦰	pessoa: cabelo vermelho	adulta adulto cabelo vermelho pessoa
🧑‍🦱	pessoa: cabelo cacheado	adulta adulto cabelo cacheado pessoa
🧑‍🦲	pessoa: careca	adulta adulto careca pessoa
🧑‍🦳	pessoa: cabelo branco	adulta adulto cabelo branco pessoa
🧑‍🦼	pessoa em cadeira de rodas motorizada	acessibilidade cadeira de rodas pessoa em cadeira de rodas motorizada
🧑‍🦼‍➡	pessoa em cadeira de rodas motorizada: de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pessoa em cadeira de rodas motorizada
🧑‍🦽	pessoa em cadeira de rodas manual	acessibilidade cadeira de rodas pessoa em cadeira de rodas manual
🧑‍🦽‍➡	pessoa em cadeira de rodas manual: de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pessoa em cadeira de rodas manual
🧑‍🧑‍🧒	família: adulto, adulto, criança	adulto criança família
🧑‍🧑‍🧒‍🧒	família: adulto, adulto, criança, criança	adulto adultos criança crianças família filha filho
🧑‍🧒	família: adulto, criança	adulto criança família
🧑‍🧒‍🧒	família: adulto, criança, criança	adulto crianças família
🧑‍🩰	bailarina	bailarino balé ballet dançarina dançarino
🧑🏻	pessoa: pele clara	adulta adulto pele clara pessoa
🧑🏻‍⚕	profissional de saúde: pele clara	cuidados de saúde enfermeira médico pele clara profissional de saúde terapeuta
🧑🏻‍⚖	juiz no tribunal: pele clara	balança juiz juiz no tribunal pele clara
🧑🏻‍✈	piloto: pele clara	avião pele clara piloto
🧑🏻‍❤‍💋‍🧑🏼	beijo: pessoa, pessoa, pele clara e pele morena clara	amor beijar beijo casal coração pele clara pele morena clara pessoa pessoas romance
🧑🏻‍❤‍💋‍🧑🏽	beijo: pessoa, pessoa, pele clara e pele morena	amor beijar beijo casal coração pele clara pele morena pessoa pessoas romance
🧑🏻‍❤‍💋‍🧑🏾	beijo: pessoa, pessoa, pele clara e pele morena escura	amor beijar beijo casal coração pele clara pele morena escura pessoa pessoas romance
🧑🏻‍❤‍💋‍🧑🏿	beijo: pessoa, pessoa, pele clara e pele escura	amor beijar beijo casal coração pele clara pele escura pessoa pessoas romance
🧑🏻‍❤‍🧑🏼	casal apaixonado: pessoa, pessoa, pele clara e pele morena clara	casal casal apaixonado casal com um coração coração pele clara pele morena clara pessoa pessoas romance
🧑🏻‍❤‍🧑🏽	casal apaixonado: pessoa, pessoa, pele clara e pele morena	casal casal apaixonado casal com um coração coração pele clara pele morena pessoa pessoas romance
🧑🏻‍❤‍🧑🏾	casal apaixonado: pessoa, pessoa, pele clara e pele morena escura	casal casal apaixonado casal com um coração coração pele clara pele morena escura pessoa pessoas romance
🧑🏻‍❤‍🧑🏿	casal apaixonado: pessoa, pessoa, pele clara e pele escura	casal casal apaixonado casal com um coração coração pele clara pele escura pessoa pessoas romance
🧑🏻‍🌾	agricultor: pele clara	agricultor jardineiro pele clara rancheiro
🧑🏻‍🍳	chef de cozinha: pele clara	chef chef de cozinha cozinheiro pele clara
🧑🏻‍🍼	pessoa alimentando bebê: pele clara	alimentando amamentação amamentar bebê homem mãe mulher neném pai pele clara pessoa recém-nascido
🧑🏻‍🎄	noel: pele clara	chapéu feliz festas gorro mamãe natal Noel pele clara pessoa
🧑🏻‍🎓	aluno: pele clara	aluno estudante graduando pele clara
🧑🏻‍🎤	cantor: pele clara	ator cantor entretenimento estrela pele clara rock
🧑🏻‍🎨	artista: pele clara	artista paleta pele clara
🧑🏻‍🏫	professora na escola: pele clara	instrutora pele clara professora professora na escola
🧑🏻‍🏭	funcionário de fábrica: pele clara	fábrica funcionário de fábrica industrial montagem pele clara trabalhador
🧑🏻‍🐰‍🧑🏼	pessoas com orelhas de coelho: pele clara e pele morena clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele morena clara
🧑🏻‍🐰‍🧑🏽	pessoas com orelhas de coelho: pele clara e pele morena	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele morena
🧑🏻‍🐰‍🧑🏾	pessoas com orelhas de coelho: pele clara e pele morena escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele morena escura
🧑🏻‍🐰‍🧑🏿	pessoas com orelhas de coelho: pele clara e pele escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele escura
🧑🏻‍💻	programador: pele clara	desenvolvedor inventor pele clara programador software tecnólogo
🧑🏻‍💼	trabalhador de escritório: pele clara	arquiteto colarinho branco gerente negócios pele clara trabalhador de escritório
🧑🏻‍🔧	mecânico trabalhando: pele clara	eletricista encanador mecânico mecânico trabalhando pele clara prestador de serviço
🧑🏻‍🔬	cientista: pele clara	biólogo cientista engenheiro físico pele clara químico
🧑🏻‍🚀	astronauta: pele clara	astronauta foguete pele clara
🧑🏻‍🚒	bombeiro: pele clara	bombeiro caminhão de bombeiros pele clara
🧑🏻‍🤝‍🧑🏻	pessoas de mãos dadas: pele clara	amigos casal dadas gêmeos mãos parceiros parceria pele clara pessoa
🧑🏻‍🤝‍🧑🏼	pessoas de mãos dadas: pele clara e pele morena clara	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele morena clara pessoa
🧑🏻‍🤝‍🧑🏽	pessoas de mãos dadas: pele clara e pele morena	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele morena pessoa
🧑🏻‍🤝‍🧑🏾	pessoas de mãos dadas: pele clara e pele morena escura	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele morena escura pessoa
🧑🏻‍🤝‍🧑🏿	pessoas de mãos dadas: pele clara e pele escura	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele escura pessoa
🧑🏻‍🦯	pessoa com bengala para cego: pele clara	acessibilidade cego pele clara pessoa com bengala para cego
🧑🏻‍🦯‍➡	pessoa com bengala para cego: pele clara e de frente para a direita	a acessibilidade cego de direita frente para pele clara pessoa com bengala para cego
🧑🏻‍🦰	pessoa: pele clara e cabelo vermelho	adulta adulto cabelo vermelho pele clara pessoa
🧑🏻‍🦱	pessoa: pele clara e cabelo cacheado	adulta adulto cabelo cacheado pele clara pessoa
🧑🏻‍🦲	pessoa: pele clara e careca	adulta adulto careca pele clara pessoa
🧑🏻‍🦳	pessoa: pele clara e cabelo branco	adulta adulto cabelo branco pele clara pessoa
🧑🏻‍🦼	pessoa em cadeira de rodas motorizada: pele clara	acessibilidade cadeira de rodas pele clara pessoa em cadeira de rodas motorizada
🧑🏻‍🦼‍➡	pessoa em cadeira de rodas motorizada: pele clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele clara pessoa em cadeira de rodas motorizada
🧑🏻‍🦽	pessoa em cadeira de rodas manual: pele clara	acessibilidade cadeira de rodas pele clara pessoa em cadeira de rodas manual
🧑🏻‍🦽‍➡	pessoa em cadeira de rodas manual: pele clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele clara pessoa em cadeira de rodas manual
🧑🏻‍🩰	bailarina: pele clara	bailarino balé ballet dançarina dançarino pele clara
🧑🏻‍🫯‍🧑🏼	pessoas lutando: pele clara e pele morena clara	combate esporte greco-romana livre luta lutador pele clara pele morena clara pessoa torneio
🧑🏻‍🫯‍🧑🏽	pessoas lutando: pele clara e pele morena	combate esporte greco-romana livre luta lutador pele clara pele morena pessoa torneio
🧑🏻‍🫯‍🧑🏾	pessoas lutando: pele clara e pele morena escura	combate esporte greco-romana livre luta lutador pele clara pele morena escura pessoa torneio
🧑🏻‍🫯‍🧑🏿	pessoas lutando: pele clara e pele escura	combate esporte greco-romana livre luta lutador pele clara pele escura pessoa torneio
🧑🏼	pessoa: pele morena clara	adulta adulto pele morena clara pessoa
🧑🏼‍⚕	profissional de saúde: pele morena clara	cuidados de saúde enfermeira médico pele morena clara profissional de saúde terapeuta
🧑🏼‍⚖	juiz no tribunal: pele morena clara	balança juiz juiz no tribunal pele morena clara
🧑🏼‍✈	piloto: pele morena clara	avião pele morena clara piloto
🧑🏼‍❤‍💋‍🧑🏻	beijo: pessoa, pessoa, pele morena clara e pele clara	amor beijar beijo casal coração pele clara pele morena clara pessoa pessoas romance
🧑🏼‍❤‍💋‍🧑🏽	beijo: pessoa, pessoa, pele morena clara e pele morena	amor beijar beijo casal coração pele morena pele morena clara pessoa pessoas romance
🧑🏼‍❤‍💋‍🧑🏾	beijo: pessoa, pessoa, pele morena clara e pele morena escura	amor beijar beijo casal coração pele morena clara pele morena escura pessoa pessoas romance
🧑🏼‍❤‍💋‍🧑🏿	beijo: pessoa, pessoa, pele morena clara e pele escura	amor beijar beijo casal coração pele escura pele morena clara pessoa pessoas romance
🧑🏼‍❤‍🧑🏻	casal apaixonado: pessoa, pessoa, pele morena clara e pele clara	casal casal apaixonado casal com um coração coração pele clara pele morena clara pessoa pessoas romance
🧑🏼‍❤‍🧑🏽	casal apaixonado: pessoa, pessoa, pele morena clara e pele morena	casal casal apaixonado casal com um coração coração pele morena pele morena clara pessoa pessoas romance
🧑🏼‍❤‍🧑🏾	casal apaixonado: pessoa, pessoa, pele morena clara e pele morena escura	casal casal apaixonado casal com um coração coração pele morena clara pele morena escura pessoa pessoas romance
🧑🏼‍❤‍🧑🏿	casal apaixonado: pessoa, pessoa, pele morena clara e pele escura	casal casal apaixonado casal com um coração coração pele escura pele morena clara pessoa pessoas romance
🧑🏼‍🌾	agricultor: pele morena clara	agricultor jardineiro pele morena clara rancheiro
🧑🏼‍🍳	chef de cozinha: pele morena clara	chef chef de cozinha cozinheiro pele morena clara
🧑🏼‍🍼	pessoa alimentando bebê: pele morena clara	alimentando amamentação amamentar bebê homem mãe mulher neném pai pele morena clara pessoa recém-nascido
🧑🏼‍🎄	noel: pele morena clara	chapéu feliz festas gorro mamãe natal Noel pele morena clara pessoa
🧑🏼‍🎓	aluno: pele morena clara	aluno estudante graduando pele morena clara
🧑🏼‍🎤	cantor: pele morena clara	ator cantor entretenimento estrela pele morena clara rock
🧑🏼‍🎨	artista: pele morena clara	artista paleta pele morena clara
🧑🏼‍🏫	professora na escola: pele morena clara	instrutora pele morena clara professora professora na escola
🧑🏼‍🏭	funcionário de fábrica: pele morena clara	fábrica funcionário de fábrica industrial montagem pele morena clara trabalhador
🧑🏼‍🐰‍🧑🏻	pessoas com orelhas de coelho: pele morena clara e pele clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele morena clara
🧑🏼‍🐰‍🧑🏽	pessoas com orelhas de coelho: pele morena clara e pele morena	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena pele morena clara
🧑🏼‍🐰‍🧑🏾	pessoas com orelhas de coelho: pele morena clara e pele morena escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena clara pele morena escura
🧑🏼‍🐰‍🧑🏿	pessoas com orelhas de coelho: pele morena clara e pele escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura pele morena clara
🧑🏼‍💻	programador: pele morena clara	desenvolvedor inventor pele morena clara programador software tecnólogo
🧑🏼‍💼	trabalhador de escritório: pele morena clara	arquiteto colarinho branco gerente negócios pele morena clara trabalhador de escritório
🧑🏼‍🔧	mecânico trabalhando: pele morena clara	eletricista encanador mecânico mecânico trabalhando pele morena clara prestador de serviço
🧑🏼‍🔬	cientista: pele morena clara	biólogo cientista engenheiro físico pele morena clara químico
🧑🏼‍🚀	astronauta: pele morena clara	astronauta foguete pele morena clara
🧑🏼‍🚒	bombeiro: pele morena clara	bombeiro caminhão de bombeiros pele morena clara
🧑🏼‍🤝‍🧑🏻	pessoas de mãos dadas: pele morena clara e pele clara	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele morena clara pessoa
🧑🏼‍🤝‍🧑🏼	pessoas de mãos dadas: pele morena clara	amigos casal dadas gêmeos mãos parceiros parceria pele morena clara pessoa
🧑🏼‍🤝‍🧑🏽	pessoas de mãos dadas: pele morena clara e pele morena	amigos casal dadas gêmeos mãos parceiros parceria pele morena pele morena clara pessoa
🧑🏼‍🤝‍🧑🏾	pessoas de mãos dadas: pele morena clara e pele morena escura	amigos casal dadas gêmeos mãos parceiros parceria pele morena clara pele morena escura pessoa
🧑🏼‍🤝‍🧑🏿	pessoas de mãos dadas: pele morena clara e pele escura	amigos casal dadas gêmeos mãos parceiros parceria pele escura pele morena clara pessoa
🧑🏼‍🦯	pessoa com bengala para cego: pele morena clara	acessibilidade cego pele morena clara pessoa com bengala para cego
🧑🏼‍🦯‍➡	pessoa com bengala para cego: pele morena clara e de frente para a direita	a acessibilidade cego de direita frente para pele morena clara pessoa com bengala para cego
🧑🏼‍🦰	pessoa: pele morena clara e cabelo vermelho	adulta adulto cabelo vermelho pele morena clara pessoa
🧑🏼‍🦱	pessoa: pele morena clara e cabelo cacheado	adulta adulto cabelo cacheado pele morena clara pessoa
🧑🏼‍🦲	pessoa: pele morena clara e careca	adulta adulto careca pele morena clara pessoa
🧑🏼‍🦳	pessoa: pele morena clara e cabelo branco	adulta adulto cabelo branco pele morena clara pessoa
🧑🏼‍🦼	pessoa em cadeira de rodas motorizada: pele morena clara	acessibilidade cadeira de rodas pele morena clara pessoa em cadeira de rodas motorizada
🧑🏼‍🦼‍➡	pessoa em cadeira de rodas motorizada: pele morena clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele morena clara pessoa em cadeira de rodas motorizada
🧑🏼‍🦽	pessoa em cadeira de rodas manual: pele morena clara	acessibilidade cadeira de rodas pele morena clara pessoa em cadeira de rodas manual
🧑🏼‍🦽‍➡	pessoa em cadeira de rodas manual: pele morena clara e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele morena clara pessoa em cadeira de rodas manual
🧑🏼‍🩰	bailarina: pele morena clara	bailarino balé ballet dançarina dançarino pele morena clara
🧑🏼‍🫯‍🧑🏻	pessoas lutando: pele morena clara e pele clara	combate esporte greco-romana livre luta lutador pele clara pele morena clara pessoa torneio
🧑🏼‍🫯‍🧑🏽	pessoas lutando: pele morena clara e pele morena	combate esporte greco-romana livre luta lutador pele morena pele morena clara pessoa torneio
🧑🏼‍🫯‍🧑🏾	pessoas lutando: pele morena clara e pele morena escura	combate esporte greco-romana livre luta lutador pele morena clara pele morena escura pessoa torneio
🧑🏼‍🫯‍🧑🏿	pessoas lutando: pele morena clara e pele escura	combate esporte greco-romana livre luta lutador pele escura pele morena clara pessoa torneio
🧑🏽	pessoa: pele morena	adulta adulto pele morena pessoa
🧑🏽‍⚕	profissional de saúde: pele morena	cuidados de saúde enfermeira médico pele morena profissional de saúde terapeuta
🧑🏽‍⚖	juiz no tribunal: pele morena	balança juiz juiz no tribunal pele morena
🧑🏽‍✈	piloto: pele morena	avião pele morena piloto
🧑🏽‍❤‍💋‍🧑🏻	beijo: pessoa, pessoa, pele morena e pele clara	amor beijar beijo casal coração pele clara pele morena pessoa pessoas romance
🧑🏽‍❤‍💋‍🧑🏼	beijo: pessoa, pessoa, pele morena e pele morena clara	amor beijar beijo casal coração pele morena pele morena clara pessoa pessoas romance
🧑🏽‍❤‍💋‍🧑🏾	beijo: pessoa, pessoa, pele morena e pele morena escura	amor beijar beijo casal coração pele morena pele morena escura pessoa pessoas romance
🧑🏽‍❤‍💋‍🧑🏿	beijo: pessoa, pessoa, pele morena e pele escura	amor beijar beijo casal coração pele escura pele morena pessoa pessoas romance
🧑🏽‍❤‍🧑🏻	casal apaixonado: pessoa, pessoa, pele morena e pele clara	casal casal apaixonado casal com um coração coração pele clara pele morena pessoa pessoas romance
🧑🏽‍❤‍🧑🏼	casal apaixonado: pessoa, pessoa, pele morena e pele morena clara	casal casal apaixonado casal com um coração coração pele morena pele morena clara pessoa pessoas romance
🧑🏽‍❤‍🧑🏾	casal apaixonado: pessoa, pessoa, pele morena e pele morena escura	casal casal apaixonado casal com um coração coração pele morena pele morena escura pessoa pessoas romance
🧑🏽‍❤‍🧑🏿	casal apaixonado: pessoa, pessoa, pele morena e pele escura	casal casal apaixonado casal com um coração coração pele escura pele morena pessoa pessoas romance
🧑🏽‍🌾	agricultor: pele morena	agricultor jardineiro pele morena rancheiro
🧑🏽‍🍳	chef de cozinha: pele morena	chef chef de cozinha cozinheiro pele morena
🧑🏽‍🍼	pessoa alimentando bebê: pele morena	alimentando amamentação amamentar bebê homem mãe mulher neném pai pele morena pessoa recém-nascido
🧑🏽‍🎄	noel: pele morena	chapéu feliz festas gorro mamãe natal Noel pele morena pessoa
🧑🏽‍🎓	aluno: pele morena	aluno estudante graduando pele morena
🧑🏽‍🎤	cantor: pele morena	ator cantor entretenimento estrela pele morena rock
🧑🏽‍🎨	artista: pele morena	artista paleta pele morena
🧑🏽‍🏫	professora na escola: pele morena	instrutora pele morena professora professora na escola
🧑🏽‍🏭	funcionário de fábrica: pele morena	fábrica funcionário de fábrica industrial montagem pele morena trabalhador
🧑🏽‍🐰‍🧑🏻	pessoas com orelhas de coelho: pele morena e pele clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele morena
🧑🏽‍🐰‍🧑🏼	pessoas com orelhas de coelho: pele morena e pele morena clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena pele morena clara
🧑🏽‍🐰‍🧑🏾	pessoas com orelhas de coelho: pele morena e pele morena escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena pele morena escura
🧑🏽‍🐰‍🧑🏿	pessoas com orelhas de coelho: pele morena e pele escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura pele morena
🧑🏽‍💻	programador: pele morena	desenvolvedor inventor pele morena programador software tecnólogo
🧑🏽‍💼	trabalhador de escritório: pele morena	arquiteto colarinho branco gerente negócios pele morena trabalhador de escritório
🧑🏽‍🔧	mecânico trabalhando: pele morena	eletricista encanador mecânico mecânico trabalhando pele morena prestador de serviço
🧑🏽‍🔬	cientista: pele morena	biólogo cientista engenheiro físico pele morena químico
🧑🏽‍🚀	astronauta: pele morena	astronauta foguete pele morena
🧑🏽‍🚒	bombeiro: pele morena	bombeiro caminhão de bombeiros pele morena
🧑🏽‍🤝‍🧑🏻	pessoas de mãos dadas: pele morena e pele clara	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele morena pessoa
🧑🏽‍🤝‍🧑🏼	pessoas de mãos dadas: pele morena e pele morena clara	amigos casal dadas gêmeos mãos parceiros parceria pele morena pele morena clara pessoa
🧑🏽‍🤝‍🧑🏽	pessoas de mãos dadas: pele morena	amigos casal dadas gêmeos mãos parceiros parceria pele morena pessoa
🧑🏽‍🤝‍🧑🏾	pessoas de mãos dadas: pele morena e pele morena escura	amigos casal dadas gêmeos mãos parceiros parceria pele morena pele morena escura pessoa
🧑🏽‍🤝‍🧑🏿	pessoas de mãos dadas: pele morena e pele escura	amigos casal dadas gêmeos mãos parceiros parceria pele escura pele morena pessoa
🧑🏽‍🦯	pessoa com bengala para cego: pele morena	acessibilidade cego pele morena pessoa com bengala para cego
🧑🏽‍🦯‍➡	pessoa com bengala para cego: pele morena e de frente para a direita	a acessibilidade cego de direita frente para pele morena pessoa com bengala para cego
🧑🏽‍🦰	pessoa: pele morena e cabelo vermelho	adulta adulto cabelo vermelho pele morena pessoa
🧑🏽‍🦱	pessoa: pele morena e cabelo cacheado	adulta adulto cabelo cacheado pele morena pessoa
🧑🏽‍🦲	pessoa: pele morena e careca	adulta adulto careca pele morena pessoa
🧑🏽‍🦳	pessoa: pele morena e cabelo branco	adulta adulto cabelo branco pele morena pessoa
🧑🏽‍🦼	pessoa em cadeira de rodas motorizada: pele morena	acessibilidade cadeira de rodas pele morena pessoa em cadeira de rodas motorizada
🧑🏽‍🦼‍➡	pessoa em cadeira de rodas motorizada: pele morena e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele morena pessoa em cadeira de rodas motorizada
🧑🏽‍🦽	pessoa em cadeira de rodas manual: pele morena	acessibilidade cadeira de rodas pele morena pessoa em cadeira de rodas manual
🧑🏽‍🦽‍➡	pessoa em cadeira de rodas manual: pele morena e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele morena pessoa em cadeira de rodas manual
🧑🏽‍🩰	bailarina: pele morena	bailarino balé ballet dançarina dançarino pele morena
🧑🏽‍🫯‍🧑🏻	pessoas lutando: pele morena e pele clara	combate esporte greco-romana livre luta lutador pele clara pele morena pessoa torneio
🧑🏽‍🫯‍🧑🏼	pessoas lutando: pele morena e pele morena clara	combate esporte greco-romana livre luta lutador pele morena pele morena clara pessoa torneio
🧑🏽‍🫯‍🧑🏾	pessoas lutando: pele morena e pele morena escura	combate esporte greco-romana livre luta lutador pele morena pele morena escura pessoa torneio
🧑🏽‍🫯‍🧑🏿	pessoas lutando: pele morena e pele escura	combate esporte greco-romana livre luta lutador pele escura pele morena pessoa torneio
🧑🏾	pessoa: pele morena escura	adulta adulto pele morena escura pessoa
🧑🏾‍⚕	profissional de saúde: pele morena escura	cuidados de saúde enfermeira médico pele morena escura profissional de saúde terapeuta
🧑🏾‍⚖	juiz no tribunal: pele morena escura	balança juiz juiz no tribunal pele morena escura
🧑🏾‍✈	piloto: pele morena escura	avião pele morena escura piloto
🧑🏾‍❤‍💋‍🧑🏻	beijo: pessoa, pessoa, pele morena escura e pele clara	amor beijar beijo casal coração pele clara pele morena escura pessoa pessoas romance
🧑🏾‍❤‍💋‍🧑🏼	beijo: pessoa, pessoa, pele morena escura e pele morena clara	amor beijar beijo casal coração pele morena clara pele morena escura pessoa pessoas romance
🧑🏾‍❤‍💋‍🧑🏽	beijo: pessoa, pessoa, pele morena escura e pele morena	amor beijar beijo casal coração pele morena pele morena escura pessoa pessoas romance
🧑🏾‍❤‍💋‍🧑🏿	beijo: pessoa, pessoa, pele morena escura e pele escura	amor beijar beijo casal coração pele escura pele morena escura pessoa pessoas romance
🧑🏾‍❤‍🧑🏻	casal apaixonado: pessoa, pessoa, pele morena escura e pele clara	casal casal apaixonado casal com um coração coração pele clara pele morena escura pessoa pessoas romance
🧑🏾‍❤‍🧑🏼	casal apaixonado: pessoa, pessoa, pele morena escura e pele morena clara	casal casal apaixonado casal com um coração coração pele morena clara pele morena escura pessoa pessoas romance
🧑🏾‍❤‍🧑🏽	casal apaixonado: pessoa, pessoa, pele morena escura e pele morena	casal casal apaixonado casal com um coração coração pele morena pele morena escura pessoa pessoas romance
🧑🏾‍❤‍🧑🏿	casal apaixonado: pessoa, pessoa, pele morena escura e pele escura	casal casal apaixonado casal com um coração coração pele escura pele morena escura pessoa pessoas romance
🧑🏾‍🌾	agricultor: pele morena escura	agricultor jardineiro pele morena escura rancheiro
🧑🏾‍🍳	chef de cozinha: pele morena escura	chef chef de cozinha cozinheiro pele morena escura
🧑🏾‍🍼	pessoa alimentando bebê: pele morena escura	alimentando amamentação amamentar bebê homem mãe mulher neném pai pele morena escura pessoa recém-nascido
🧑🏾‍🎄	noel: pele morena escura	chapéu feliz festas gorro mamãe natal Noel pele morena escura pessoa
🧑🏾‍🎓	aluno: pele morena escura	aluno estudante graduando pele morena escura
🧑🏾‍🎤	cantor: pele morena escura	ator cantor entretenimento estrela pele morena escura rock
🧑🏾‍🎨	artista: pele morena escura	artista paleta pele morena escura
🧑🏾‍🏫	professora na escola: pele morena escura	instrutora pele morena escura professora professora na escola
🧑🏾‍🏭	funcionário de fábrica: pele morena escura	fábrica funcionário de fábrica industrial montagem pele morena escura trabalhador
🧑🏾‍🐰‍🧑🏻	pessoas com orelhas de coelho: pele morena escura e pele clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele morena escura
🧑🏾‍🐰‍🧑🏼	pessoas com orelhas de coelho: pele morena escura e pele morena clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena clara pele morena escura
🧑🏾‍🐰‍🧑🏽	pessoas com orelhas de coelho: pele morena escura e pele morena	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele morena pele morena escura
🧑🏾‍🐰‍🧑🏿	pessoas com orelhas de coelho: pele morena escura e pele escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura pele morena escura
🧑🏾‍💻	programador: pele morena escura	desenvolvedor inventor pele morena escura programador software tecnólogo
🧑🏾‍💼	trabalhador de escritório: pele morena escura	arquiteto colarinho branco gerente negócios pele morena escura trabalhador de escritório
🧑🏾‍🔧	mecânico trabalhando: pele morena escura	eletricista encanador mecânico mecânico trabalhando pele morena escura prestador de serviço
🧑🏾‍🔬	cientista: pele morena escura	biólogo cientista engenheiro físico pele morena escura químico
🧑🏾‍🚀	astronauta: pele morena escura	astronauta foguete pele morena escura
🧑🏾‍🚒	bombeiro: pele morena escura	bombeiro caminhão de bombeiros pele morena escura
🧑🏾‍🤝‍🧑🏻	pessoas de mãos dadas: pele morena escura e pele clara	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele morena escura pessoa
🧑🏾‍🤝‍🧑🏼	pessoas de mãos dadas: pele morena escura e pele morena clara	amigos casal dadas gêmeos mãos parceiros parceria pele morena clara pele morena escura pessoa
🧑🏾‍🤝‍🧑🏽	pessoas de mãos dadas: pele morena escura e pele morena	amigos casal dadas gêmeos mãos parceiros parceria pele morena pele morena escura pessoa
🧑🏾‍🤝‍🧑🏾	pessoas de mãos dadas: pele morena escura	amigos casal dadas gêmeos mãos parceiros parceria pele morena escura pessoa
🧑🏾‍🤝‍🧑🏿	pessoas de mãos dadas: pele morena escura e pele escura	amigos casal dadas gêmeos mãos parceiros parceria pele escura pele morena escura pessoa
🧑🏾‍🦯	pessoa com bengala para cego: pele morena escura	acessibilidade cego pele morena escura pessoa com bengala para cego
🧑🏾‍🦯‍➡	pessoa com bengala para cego: pele morena escura e de frente para a direita	a acessibilidade cego de direita frente para pele morena escura pessoa com bengala para cego
🧑🏾‍🦰	pessoa: pele morena escura e cabelo vermelho	adulta adulto cabelo vermelho pele morena escura pessoa
🧑🏾‍🦱	pessoa: pele morena escura e cabelo cacheado	adulta adulto cabelo cacheado pele morena escura pessoa
🧑🏾‍🦲	pessoa: pele morena escura e careca	adulta adulto careca pele morena escura pessoa
🧑🏾‍🦳	pessoa: pele morena escura e cabelo branco	adulta adulto cabelo branco pele morena escura pessoa
🧑🏾‍🦼	pessoa em cadeira de rodas motorizada: pele morena escura	acessibilidade cadeira de rodas pele morena escura pessoa em cadeira de rodas motorizada
🧑🏾‍🦼‍➡	pessoa em cadeira de rodas motorizada: pele morena escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele morena escura pessoa em cadeira de rodas motorizada
🧑🏾‍🦽	pessoa em cadeira de rodas manual: pele morena escura	acessibilidade cadeira de rodas pele morena escura pessoa em cadeira de rodas manual
🧑🏾‍🦽‍➡	pessoa em cadeira de rodas manual: pele morena escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele morena escura pessoa em cadeira de rodas manual
🧑🏾‍🩰	bailarina: pele morena escura	bailarino balé ballet dançarina dançarino pele morena escura
🧑🏾‍🫯‍🧑🏻	pessoas lutando: pele morena escura e pele clara	combate esporte greco-romana livre luta lutador pele clara pele morena escura pessoa torneio
🧑🏾‍🫯‍🧑🏼	pessoas lutando: pele morena escura e pele morena clara	combate esporte greco-romana livre luta lutador pele morena clara pele morena escura pessoa torneio
🧑🏾‍🫯‍🧑🏽	pessoas lutando: pele morena escura e pele morena	combate esporte greco-romana livre luta lutador pele morena pele morena escura pessoa torneio
🧑🏾‍🫯‍🧑🏿	pessoas lutando: pele morena escura e pele escura	combate esporte greco-romana livre luta lutador pele escura pele morena escura pessoa torneio
🧑🏿	pessoa: pele escura	adulta adulto pele escura pessoa
🧑🏿‍⚕	profissional de saúde: pele escura	cuidados de saúde enfermeira médico pele escura profissional de saúde terapeuta
🧑🏿‍⚖	juiz no tribunal: pele escura	balança juiz juiz no tribunal pele escura
🧑🏿‍✈	piloto: pele escura	avião pele escura piloto
🧑🏿‍❤‍💋‍🧑🏻	beijo: pessoa, pessoa, pele escura e pele clara	amor beijar beijo casal coração pele clara pele escura pessoa pessoas romance
🧑🏿‍❤‍💋‍🧑🏼	beijo: pessoa, pessoa, pele escura e pele morena clara	amor beijar beijo casal coração pele escura pele morena clara pessoa pessoas romance
🧑🏿‍❤‍💋‍🧑🏽	beijo: pessoa, pessoa, pele escura e pele morena	amor beijar beijo casal coração pele escura pele morena pessoa pessoas romance
🧑🏿‍❤‍💋‍🧑🏾	beijo: pessoa, pessoa, pele escura e pele morena escura	amor beijar beijo casal coração pele escura pele morena escura pessoa pessoas romance
🧑🏿‍❤‍🧑🏻	casal apaixonado: pessoa, pessoa, pele escura e pele clara	casal casal apaixonado casal com um coração coração pele clara pele escura pessoa pessoas romance
🧑🏿‍❤‍🧑🏼	casal apaixonado: pessoa, pessoa, pele escura e pele morena clara	casal casal apaixonado casal com um coração coração pele escura pele morena clara pessoa pessoas romance
🧑🏿‍❤‍🧑🏽	casal apaixonado: pessoa, pessoa, pele escura e pele morena	casal casal apaixonado casal com um coração coração pele escura pele morena pessoa pessoas romance
🧑🏿‍❤‍🧑🏾	casal apaixonado: pessoa, pessoa, pele escura e pele morena escura	casal casal apaixonado casal com um coração coração pele escura pele morena escura pessoa pessoas romance
🧑🏿‍🌾	agricultor: pele escura	agricultor jardineiro pele escura rancheiro
🧑🏿‍🍳	chef de cozinha: pele escura	chef chef de cozinha cozinheiro pele escura
🧑🏿‍🍼	pessoa alimentando bebê: pele escura	alimentando amamentação amamentar bebê homem mãe mulher neném pai pele escura pessoa recém-nascido
🧑🏿‍🎄	noel: pele escura	chapéu feliz festas gorro mamãe natal Noel pele escura pessoa
🧑🏿‍🎓	aluno: pele escura	aluno estudante graduando pele escura
🧑🏿‍🎤	cantor: pele escura	ator cantor entretenimento estrela pele escura rock
🧑🏿‍🎨	artista: pele escura	artista paleta pele escura
🧑🏿‍🏫	professora na escola: pele escura	instrutora pele escura professora professora na escola
🧑🏿‍🏭	funcionário de fábrica: pele escura	fábrica funcionário de fábrica industrial montagem pele escura trabalhador
🧑🏿‍🐰‍🧑🏻	pessoas com orelhas de coelho: pele escura e pele clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele clara pele escura
🧑🏿‍🐰‍🧑🏼	pessoas com orelhas de coelho: pele escura e pele morena clara	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura pele morena clara
🧑🏿‍🐰‍🧑🏽	pessoas com orelhas de coelho: pele escura e pele morena	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura pele morena
🧑🏿‍🐰‍🧑🏾	pessoas com orelhas de coelho: pele escura e pele morena escura	amigas coelho dançar dançarinas festa gêmeas melhores orelhas pele escura pele morena escura
🧑🏿‍💻	programador: pele escura	desenvolvedor inventor pele escura programador software tecnólogo
🧑🏿‍💼	trabalhador de escritório: pele escura	arquiteto colarinho branco gerente negócios pele escura trabalhador de escritório
🧑🏿‍🔧	mecânico trabalhando: pele escura	eletricista encanador mecânico mecânico trabalhando pele escura prestador de serviço
🧑🏿‍🔬	cientista: pele escura	biólogo cientista engenheiro físico pele escura químico
🧑🏿‍🚀	astronauta: pele escura	astronauta foguete pele escura
🧑🏿‍🚒	bombeiro: pele escura	bombeiro caminhão de bombeiros pele escura
🧑🏿‍🤝‍🧑🏻	pessoas de mãos dadas: pele escura e pele clara	amigos casal dadas gêmeos mãos parceiros parceria pele clara pele escura pessoa
🧑🏿‍🤝‍🧑🏼	pessoas de mãos dadas: pele escura e pele morena clara	amigos casal dadas gêmeos mãos parceiros parceria pele escura pele morena clara pessoa
🧑🏿‍🤝‍🧑🏽	pessoas de mãos dadas: pele escura e pele morena	amigos casal dadas gêmeos mãos parceiros parceria pele escura pele morena pessoa
🧑🏿‍🤝‍🧑🏾	pessoas de mãos dadas: pele escura e pele morena escura	amigos casal dadas gêmeos mãos parceiros parceria pele escura pele morena escura pessoa
🧑🏿‍🤝‍🧑🏿	pessoas de mãos dadas: pele escura	amigos casal dadas gêmeos mãos parceiros parceria pele escura pessoa
🧑🏿‍🦯	pessoa com bengala para cego: pele escura	acessibilidade cego pele escura pessoa com bengala para cego
🧑🏿‍🦯‍➡	pessoa com bengala para cego: pele escura e de frente para a direita	a acessibilidade cego de direita frente para pele escura pessoa com bengala para cego
🧑🏿‍🦰	pessoa: pele escura e cabelo vermelho	adulta adulto cabelo vermelho pele escura pessoa
🧑🏿‍🦱	pessoa: pele escura e cabelo cacheado	adulta adulto cabelo cacheado pele escura pessoa
🧑🏿‍🦲	pessoa: pele escura e careca	adulta adulto careca pele escura pessoa
🧑🏿‍🦳	pessoa: pele escura e cabelo branco	adulta adulto cabelo branco pele escura pessoa
🧑🏿‍🦼	pessoa em cadeira de rodas motorizada: pele escura	acessibilidade cadeira de rodas pele escura pessoa em cadeira de rodas motorizada
🧑🏿‍🦼‍➡	pessoa em cadeira de rodas motorizada: pele escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele escura pessoa em cadeira de rodas motorizada
🧑🏿‍🦽	pessoa em cadeira de rodas manual: pele escura	acessibilidade cadeira de rodas pele escura pessoa em cadeira de rodas manual
🧑🏿‍🦽‍➡	pessoa em cadeira de rodas manual: pele escura e de frente para a direita	a acessibilidade cadeira de rodas de direita frente para pele escura pessoa em cadeira de rodas manual
🧑🏿‍🩰	bailarina: pele escura	bailarino balé ballet dançarina dançarino pele escura
🧑🏿‍🫯‍🧑🏻	pessoas lutando: pele escura e pele clara	combate esporte greco-romana livre luta lutador pele clara pele escura pessoa torneio
🧑🏿‍🫯‍🧑🏼	pessoas lutando: pele escura e pele morena clara	combate esporte greco-romana livre luta lutador pele escura pele morena clara pessoa torneio
🧑🏿‍🫯‍🧑🏽	pessoas lutando: pele escura e pele morena	combate esporte greco-romana livre luta lutador pele escura pele morena pessoa torneio
🧑🏿‍🫯‍🧑🏾	pessoas lutando: pele escura e pele morena escura	combate esporte greco-romana livre luta lutador pele escura pele morena escura pessoa torneio
🧒	criança	criança filho jovem neto pequeno
🧒🏻	criança: pele clara	criança filho jovem neto pele clara pequeno
🧒🏼	criança: pele morena clara	criança filho jovem neto pele morena clara pequeno
🧒🏽	criança: pele morena	criança filho jovem neto pele morena pequeno
🧒🏾	criança: pele morena escura	criança filho jovem neto pele morena escura pequeno
🧒🏿	criança: pele escura	criança filho jovem neto pele escura pequeno
🧓	idoso	adulto avô idoso sábio velho vovó
🧓🏻	idoso: pele clara	adulto avô idoso pele clara sábio velho vovó
🧓🏼	idoso: pele morena clara	adulto avô idoso pele morena clara sábio velho vovó
🧓🏽	idoso: pele morena	adulto avô idoso pele morena sábio velho vovó
🧓🏾	idoso: pele morena escura	adulto avô idoso pele morena escura sábio velho vovó
🧓🏿	idoso: pele escura	adulto avô idoso pele escura sábio velho vovó
🧔	homem: barba	barba barbudo homem pessoa
🧔‍♀	mulher: barba	barba mulher mulher: barba
🧔‍♂	homem: barbudo	barba homem homem: barba homem: barbudo
🧔🏻	homem: pele clara e barba	barba barbudo homem pele clara pessoa
🧔🏻‍♀	mulher: pele clara e barba	barba mulher mulher: barba pele clara
🧔🏻‍♂	homem: pele clara e barbudo	barba barbudo homem homem: barba homem: barbudo pele clara
🧔🏼	homem: pele morena clara e barba	barba barbudo homem pele morena clara pessoa
🧔🏼‍♀	mulher: pele morena clara e barba	barba mulher mulher: barba pele morena clara
🧔🏼‍♂	homem: pele morena clara e barbudo	barba barbudo homem homem: barba homem: barbudo pele morena clara
🧔🏽	homem: pele morena e barba	barba barbudo homem pele morena pessoa
🧔🏽‍♀	mulher: pele morena e barba	barba mulher mulher: barba pele morena
🧔🏽‍♂	homem: pele morena e barbudo	barba barbudo homem homem: barba homem: barbudo pele morena
🧔🏾	homem: pele morena escura e barba	barba barbudo homem pele morena escura pessoa
🧔🏾‍♀	mulher: pele morena escura e barba	barba mulher mulher: barba pele morena escura
🧔🏾‍♂	homem: pele morena escura e barbudo	barba barbudo homem homem: barba homem: barbudo pele morena escura
🧔🏿	homem: pele escura e barba	barba barbudo homem pele escura pessoa
🧔🏿‍♀	mulher: pele escura e barba	barba mulher mulher: barba pele escura
🧔🏿‍♂	homem: pele escura e barbudo	barba barbudo homem homem: barba homem: barbudo pele escura
🧕	mulher com véu	cabeça hijab lenço mulher
🧕🏻	mulher com véu: pele clara	cabeça hijab lenço mulher pele clara
🧕🏼	mulher com véu: pele morena clara	cabeça hijab lenço mulher pele morena clara
🧕🏽	mulher com véu: pele morena	cabeça hijab lenço mulher pele morena
🧕🏾	mulher com véu: pele morena escura	cabeça hijab lenço mulher pele morena escura
🧕🏿	mulher com véu: pele escura	cabeça hijab lenço mulher pele escura
🧖	pessoa na sauna	banho homem mulher pessoa relaxar sauna spa
🧖‍♀	mulher na sauna	mulher na sauna sauna
🧖‍♂	homem na sauna	homem na sauna sauna
🧖🏻	pessoa na sauna: pele clara	banho homem mulher pele clara pessoa relaxar sauna spa
🧖🏻‍♀	mulher na sauna: pele clara	mulher na sauna pele clara sauna
🧖🏻‍♂	homem na sauna: pele clara	homem na sauna pele clara sauna
🧖🏼	pessoa na sauna: pele morena clara	banho homem mulher pele morena clara pessoa relaxar sauna spa
🧖🏼‍♀	mulher na sauna: pele morena clara	mulher na sauna pele morena clara sauna
🧖🏼‍♂	homem na sauna: pele morena clara	homem na sauna pele morena clara sauna
🧖🏽	pessoa na sauna: pele morena	banho homem mulher pele morena pessoa relaxar sauna spa
🧖🏽‍♀	mulher na sauna: pele morena	mulher na sauna pele morena sauna
🧖🏽‍♂	homem na sauna: pele morena	homem na sauna pele morena sauna
🧖🏾	pessoa na sauna: pele morena escura	banho homem mulher pele morena escura pessoa relaxar sauna spa
🧖🏾‍♀	mulher na sauna: pele morena escura	mulher na sauna pele morena escura sauna
🧖🏾‍♂	homem na sauna: pele morena escura	homem na sauna pele morena escura sauna
🧖🏿	pessoa na sauna: pele escura	banho homem mulher pele escura pessoa relaxar sauna spa
🧖🏿‍♀	mulher na sauna: pele escura	mulher na sauna pele escura sauna
🧖🏿‍♂	homem na sauna: pele escura	homem na sauna pele escura sauna
🧗	pessoa escalando	alpinista escalada escalando escalar esporte montanha
🧗‍♀	mulher escalando	escalar mulher escalando
🧗‍♂	homem escalando	escalar homem escalando
🧗🏻	pessoa escalando: pele clara	alpinista escalada escalando escalar esporte montanha pele clara
🧗🏻‍♀	mulher escalando: pele clara	escalar mulher escalando pele clara
🧗🏻‍♂	homem escalando: pele clara	escalar homem escalando pele clara
🧗🏼	pessoa escalando: pele morena clara	alpinista escalada escalando escalar esporte montanha pele morena clara
🧗🏼‍♀	mulher escalando: pele morena clara	escalar mulher escalando pele morena clara
🧗🏼‍♂	homem escalando: pele morena clara	escalar homem escalando pele morena clara
🧗🏽	pessoa escalando: pele morena	alpinista escalada escalando escalar esporte montanha pele morena
🧗🏽‍♀	mulher escalando: pele morena	escalar mulher escalando pele morena
🧗🏽‍♂	homem escalando: pele morena	escalar homem escalando pele morena
🧗🏾	pessoa escalando: pele morena escura	alpinista escalada escalando escalar esporte montanha pele morena escura
🧗🏾‍♀	mulher escalando: pele morena escura	escalar mulher escalando pele morena escura
🧗🏾‍♂	homem escalando: pele morena escura	escalar homem escalando pele morena escura
🧗🏿	pessoa escalando: pele escura	alpinista escalada escalando escalar esporte montanha pele escura
🧗🏿‍♀	mulher escalando: pele escura	escalar mulher escalando pele escura
🧗🏿‍♂	homem escalando: pele escura	escalar homem escalando pele escura
🧘	pessoa na posição de lótus	cruzadas ioga lótus meditação pernas posição postura relaxar serenidade yoga zen
🧘‍♀	mulher na posição de lótus	ioga meditação mulher na posição de lótus yoga
🧘‍♂	homem na posição de lótus	homem na posição de lótus ioga meditação yoga
🧘🏻	pessoa na posição de lótus: pele clara	cruzadas ioga lótus meditação pele clara pernas posição postura relaxar serenidade yoga zen
🧘🏻‍♀	mulher na posição de lótus: pele clara	ioga meditação mulher na posição de lótus pele clara yoga
🧘🏻‍♂	homem na posição de lótus: pele clara	homem na posição de lótus ioga meditação pele clara yoga
🧘🏼	pessoa na posição de lótus: pele morena clara	cruzadas ioga lótus meditação pele morena clara pernas posição postura relaxar serenidade yoga zen
🧘🏼‍♀	mulher na posição de lótus: pele morena clara	ioga meditação mulher na posição de lótus pele morena clara yoga
🧘🏼‍♂	homem na posição de lótus: pele morena clara	homem na posição de lótus ioga meditação pele morena clara yoga
🧘🏽	pessoa na posição de lótus: pele morena	cruzadas ioga lótus meditação pele morena pernas posição postura relaxar serenidade yoga zen
🧘🏽‍♀	mulher na posição de lótus: pele morena	ioga meditação mulher na posição de lótus pele morena yoga
🧘🏽‍♂	homem na posição de lótus: pele morena	homem na posição de lótus ioga meditação pele morena yoga
🧘🏾	pessoa na posição de lótus: pele morena escura	cruzadas ioga lótus meditação pele morena escura pernas posição postura relaxar serenidade yoga zen
🧘🏾‍♀	mulher na posição de lótus: pele morena escura	ioga meditação mulher na posição de lótus pele morena escura yoga
🧘🏾‍♂	homem na posição de lótus: pele morena escura	homem na posição de lótus ioga meditação pele morena escura yoga
🧘🏿	pessoa na posição de lótus: pele escura	cruzadas ioga lótus meditação pele escura pernas posição postura relaxar serenidade yoga zen
🧘🏿‍♀	mulher na posição de lótus: pele escura	ioga meditação mulher na posição de lótus pele escura yoga
🧘🏿‍♂	homem na posição de lótus: pele escura	homem na posição de lótus ioga meditação pele escura yoga
🧙	mago	bruxa fantasia feiticeira feiticeiro feitiço maga magia mago rpg
🧙‍♀	maga	bruxa feiticeira maga
🧙‍♂	homem mago	feiticeiro homem mago mago
🧙🏻	mago: pele clara	bruxa fantasia feiticeira feiticeiro feitiço maga magia mago pele clara rpg
🧙🏻‍♀	maga: pele clara	bruxa feiticeira maga pele clara
🧙🏻‍♂	homem mago: pele clara	feiticeiro homem mago mago pele clara
🧙🏼	mago: pele morena clara	bruxa fantasia feiticeira feiticeiro feitiço maga magia mago pele morena clara rpg
🧙🏼‍♀	maga: pele morena clara	bruxa feiticeira maga pele morena clara
🧙🏼‍♂	homem mago: pele morena clara	feiticeiro homem mago mago pele morena clara
🧙🏽	mago: pele morena	bruxa fantasia feiticeira feiticeiro feitiço maga magia mago pele morena rpg
🧙🏽‍♀	maga: pele morena	bruxa feiticeira maga pele morena
🧙🏽‍♂	homem mago: pele morena	feiticeiro homem mago mago pele morena
🧙🏾	mago: pele morena escura	bruxa fantasia feiticeira feiticeiro feitiço maga magia mago pele morena escura rpg
🧙🏾‍♀	maga: pele morena escura	bruxa feiticeira maga pele morena escura
🧙🏾‍♂	homem mago: pele morena escura	feiticeiro homem mago mago pele morena escura
🧙🏿	mago: pele escura	bruxa fantasia feiticeira feiticeiro feitiço maga magia mago pele escura rpg
🧙🏿‍♀	maga: pele escura	bruxa feiticeira maga pele escura
🧙🏿‍♂	homem mago: pele escura	feiticeiro homem mago mago pele escura
🧚	fada	asas conto encantado fada fantasia ser
🧚‍♀	mulher fada	fada mulher fada
🧚‍♂	homem fada	fada homem fada
🧚🏻	fada: pele clara	asas conto encantado fada fantasia pele clara ser
🧚🏻‍♀	mulher fada: pele clara	fada mulher fada pele clara
🧚🏻‍♂	homem fada: pele clara	fada homem fada pele clara
🧚🏼	fada: pele morena clara	asas conto encantado fada fantasia pele morena clara ser
🧚🏼‍♀	mulher fada: pele morena clara	fada mulher fada pele morena clara
🧚🏼‍♂	homem fada: pele morena clara	fada homem fada pele morena clara
🧚🏽	fada: pele morena	asas conto encantado fada fantasia pele morena ser
🧚🏽‍♀	mulher fada: pele morena	fada mulher fada pele morena
🧚🏽‍♂	homem fada: pele morena	fada homem fada pele morena
🧚🏾	fada: pele morena escura	asas conto encantado fada fantasia pele morena escura ser
🧚🏾‍♀	mulher fada: pele morena escura	fada mulher fada pele morena escura
🧚🏾‍♂	homem fada: pele morena escura	fada homem fada pele morena escura
🧚🏿	fada: pele escura	asas conto encantado fada fantasia pele escura ser
🧚🏿‍♀	mulher fada: pele escura	fada mulher fada pele escura
🧚🏿‍♂	homem fada: pele escura	fada homem fada pele escura
🧛	vampiro	assustador bruxas dia drácula fantasia halloween monstro sangue terror vampiro
🧛‍♀	mulher vampira	mulher vampira vampira
🧛‍♂	homem vampiro	Drácula homem vampiro vampiro
🧛🏻	vampiro: pele clara	assustador bruxas dia drácula fantasia halloween monstro pele clara sangue terror vampiro
🧛🏻‍♀	mulher vampira: pele clara	mulher vampira pele clara vampira
🧛🏻‍♂	homem vampiro: pele clara	Drácula homem vampiro pele clara vampiro
🧛🏼	vampiro: pele morena clara	assustador bruxas dia drácula fantasia halloween monstro pele morena clara sangue terror vampiro
🧛🏼‍♀	mulher vampira: pele morena clara	mulher vampira pele morena clara vampira
🧛🏼‍♂	homem vampiro: pele morena clara	Drácula homem vampiro pele morena clara vampiro
🧛🏽	vampiro: pele morena	assustador bruxas dia drácula fantasia halloween monstro pele morena sangue terror vampiro
🧛🏽‍♀	mulher vampira: pele morena	mulher vampira pele morena vampira
🧛🏽‍♂	homem vampiro: pele morena	Drácula homem vampiro pele morena vampiro
🧛🏾	vampiro: pele morena escura	assustador bruxas dia drácula fantasia halloween monstro pele morena escura sangue terror vampiro
🧛🏾‍♀	mulher vampira: pele morena escura	mulher vampira pele morena escura vampira
🧛🏾‍♂	homem vampiro: pele morena escura	Drácula homem vampiro pele morena escura vampiro
🧛🏿	vampiro: pele escura	assustador bruxas dia drácula fantasia halloween monstro pele escura sangue terror vampiro
🧛🏿‍♀	mulher vampira: pele escura	mulher vampira pele escura vampira
🧛🏿‍♂	homem vampiro: pele escura	Drácula homem vampiro pele escura vampiro
🧜	pessoa sereia	canto cauda contos criatura fada fundo mar oceano ser encantado sereia sirene tridente
🧜‍♀	sereia	sereia
🧜‍♂	sereio	sereio Tritão
🧜🏻	pessoa sereia: pele clara	canto cauda contos criatura fada fundo mar oceano pele clara ser encantado sereia sirene tridente
🧜🏻‍♀	sereia: pele clara	pele clara sereia
🧜🏻‍♂	sereio: pele clara	pele clara sereio Tritão
🧜🏼	pessoa sereia: pele morena clara	canto cauda contos criatura fada fundo mar oceano pele morena clara ser encantado sereia sirene tridente
🧜🏼‍♀	sereia: pele morena clara	pele morena clara sereia
🧜🏼‍♂	sereio: pele morena clara	pele morena clara sereio Tritão
🧜🏽	pessoa sereia: pele morena	canto cauda contos criatura fada fundo mar oceano pele morena ser encantado sereia sirene tridente
🧜🏽‍♀	sereia: pele morena	pele morena sereia
🧜🏽‍♂	sereio: pele morena	pele morena sereio Tritão
🧜🏾	pessoa sereia: pele morena escura	canto cauda contos criatura fada fundo mar oceano pele morena escura ser encantado sereia sirene tridente
🧜🏾‍♀	sereia: pele morena escura	pele morena escura sereia
🧜🏾‍♂	sereio: pele morena escura	pele morena escura sereio Tritão
🧜🏿	pessoa sereia: pele escura	canto cauda contos criatura fada fundo mar oceano pele escura ser encantado sereia sirene tridente
🧜🏿‍♀	sereia: pele escura	pele escura sereia
🧜🏿‍♂	sereio: pele escura	pele escura sereio Tritão
🧝	elfo	duende elfo fantasia légolas magia mágico místico rpg ser encantado
🧝‍♀	elfa	duende mulher elfa
🧝‍♂	elfo homem	duende homem elfo elfo homem
🧝🏻	elfo: pele clara	duende elfo fantasia légolas magia mágico místico pele clara rpg ser encantado
🧝🏻‍♀	elfa: pele clara	duende mulher elfa pele clara
🧝🏻‍♂	elfo homem: pele clara	duende homem elfo elfo homem pele clara
🧝🏼	elfo: pele morena clara	duende elfo fantasia légolas magia mágico místico pele morena clara rpg ser encantado
🧝🏼‍♀	elfa: pele morena clara	duende mulher elfa pele morena clara
🧝🏼‍♂	elfo homem: pele morena clara	duende homem elfo elfo homem pele morena clara
🧝🏽	elfo: pele morena	duende elfo fantasia légolas magia mágico místico pele morena rpg ser encantado
🧝🏽‍♀	elfa: pele morena	duende mulher elfa pele morena
🧝🏽‍♂	elfo homem: pele morena	duende homem elfo elfo homem pele morena
🧝🏾	elfo: pele morena escura	duende elfo fantasia légolas magia mágico místico pele morena escura rpg ser encantado
🧝🏾‍♀	elfa: pele morena escura	duende mulher elfa pele morena escura
🧝🏾‍♂	elfo homem: pele morena escura	duende homem elfo elfo homem pele morena escura
🧝🏿	elfo: pele escura	duende elfo fantasia légolas magia mágico místico pele escura rpg ser encantado
🧝🏿‍♀	elfa: pele escura	duende mulher elfa pele escura
🧝🏿‍♂	elfo homem: pele escura	duende homem elfo elfo homem pele escura
🧞	gênio	desejos fantasia gênio lâmpada mágica místico
🧞‍♀	mulher gênio	mulher gênio
🧞‍♂	homem gênio	homem gênio
🧟	zumbi	apocalipse assustador bruxas dia halloween morto-vivo terror zumbi
🧟‍♀	mulher zumbi	cazumbi mulher zumbi
🧟‍♂	homem zumbi	cazumbi homem zumbi
🧠	cérebro	cérebro inteligência inteligente
🧡	coração laranja	coração emoção laranja s2
🧢	boné	boné boné de beisebol chapéu
🧣	cachecol	cachecol frio inverno pescoço
🧤	luvas	inverno luva mão
🧥	casaco	agasalho blusa casaco frio jaqueta
🧦	meias	meia meião
🧧	envelope vermelho	boa sorte dinheiro envelope vermelho hóngbāo lai see presente
🧨	bombinha	artifício bomba bombinha chiando dinamite estourar explosivo faísca fogo luz pirotecnia roubada
🧩	quebra-cabeça	dica encaixe peça quebra-cabeça
🧪	tubo de ensaio	ciência ensaio experiência experimento laboratório química químico tubo
🧫	placa de Petri	bactéria biologia biologista biólogo ciência cultura laboratório Petri placa
🧬	dna	biologista biólogo código dna evolução gene genética genético vida
🧭	bússola	bússola bússola magnética direção ímã magnético navegação norte orientação pontos cardeais
🧮	ábaco	ábaco calculadora cálculo matemática número
🧯	extintor de incêndio	apagar extinguir extintor fogo incêndio
🧰	caixa de ferramentas	caixa ferramenta mecânico vermelha
🧱	tijolo	argamassa argila cimento muro parede terra tijolo
🧲	ímã	atração ferradura ímã magnético positivo-negativo
🧳	mala	bagagem mala rodinhas viagem
🧴	frasco de loção	condicionador creme frasco hidratante loção protetor shampoo solar xampu
🧵	carretel	agulha barbante carretel costura linha
🧶	novelo	bola crochê lã novelo tricô tricotar
🧷	alfinete de segurança	alfinete alfinete de segurança fralda punk rock
🧸	ursinho de pelúcia	bichinho brinquedo enchimento pelúcia ursinho urso
🧹	vassoura	bruxa limpar limpeza varrer vassoura
🧺	cesta	agrícola agricultura cesta lavanderia lavoura piquenique roupa suja
🧻	rolo de papel	higiênico papel rolo toalha
🧼	sabonete	banho barra espuma limpar limpeza sabonete saboneteira
🧽	esponja	absorção absorvente encharcar esponja limpeza porosa poroso
🧾	recibo	contabilidade escrituração evidência fatura prova recibo
🧿	olho grego	amuleto conta grego mau-olhado miçanga nazar olho talismã
🩰	sapatilha de balé	bailarina balé dança sapatilha
🩱	maiô	banho maiô nadar praia roupa
🩲	cueca	banho cueca íntima nadar praia roupa sunga
🩳	shorts	banho bermuda nadar praia roupa shorts
🩴	chinelo	alpargatas chinelo piscina praia rasteirinha sandália
🩵	coração azul-claro	adorar adorei amo você amor coração emoção especial fofo gostar gostei te amo
🩶	coração cinza	adorar adorei amo você amor coração emoção especial gostar gostei te amo
🩷	coração rosa	adorável adorei amo você amor coração curtir emoção especial fofo gostar gostei te amo
🩸	gota de sangue	doação gota medicina menstruação sangrar sangue
🩹	atadura adesiva	adesiva atadura bandaid bandeide curativo
🩺	estetoscópio	coração estetoscópio médica medicina médico tum tum
🩻	raio x	doutor esqueleto médico ossos radiografia raio x
🩼	muleta	ajuda bastão bengala deficiência desculpa lesão machucar mobilidade muleta
🪀	ioiô	brinquedo flutua ioiô
🪁	pipa	papagaio pipa planar voar
🪂	paraquedas	asa-delta paraquedas paraquedista parasail saltar de paraquedas
🪃	bumerangue	aborígene arma austrália bumerangue rebote repercussão
🪄	varinha mágica	bruxa condão magia mágica mago varinha
🪅	pinhata	cinco de maio comemoração doce festa festival pinhata
🪆	boneca russa	boneca matriosca matrioska russa
🪇	maracás	chacoalhar chocalho dança festa instrumento maraca maracas maracás mexer música percussão
🪈	flauta	banda flauta flautim instrumento marcial música orquestra pífano pife sopro tubo
🪉	harpa	amor cupido harpa instrumento música orquestra
🪊	trombone	instrumento jazz música sopro triste
🪋	meteoro	apocalipse bola de fogo espaço estrela gravidade queda rocha
🪌	borracha	apagar correção desenho desfazer equívoco erro escrita excluir passar remover
🪍	rede com cabo	armadilha capturar coletar malha
🪎	baú de tesouro	dinheiro joia joias ouro prata prêmio riqueza tesouro
🪏	pá	buraco cavar pá pazinha
🪐	planeta com anéis	anéis planeta saturnino saturno
🪑	cadeira	assento cadeira sentar
🪒	lâmina	afiada afiado barbeador barbear depilar gilete lâmina raspar
🪓	machado	cortar machado madeira partir
🪔	lâmpada de óleo	diya lâmpada lâmpada de óleo óleo
🪕	banjo	banjo cordas instrumento música
🪖	capacete militar	capacete exército guerra guerreiro militar soldado
🪗	acordeão	acordeão concertina instrumento música sanfona
🪘	tambor comprido	atabaque batida comprido conga instrumento percussão ritmo tambor
🪙	moeda	dinheiro dólar euro metal moeda ouro prata real rica rico tesouro
🪚	serrote	carpinteiro cortar ferramenta madeira serra serrar serrote
🪛	chave de fenda	chave de fenda ferramenta
🪜	escada	degrau escada mão subir
🪝	gancho	atração para venda bandido curva gancho pegar prender
🪞	espelho	espéculo espelho maquiagem refletor reflexão reflexo
🪟	janela	abertura ar fresco janela quadro transparente vidro vista
🪠	desentupidor	banheiro cocô desentupidor encanador fezes sanitário sucção vaso
🪡	agulha de costura	agulha alfaiataria bordados costura linha pontos suturas vagonite
🪢	nó	amarrar corda cordel emaranhado fio laço marinheiro nó
🪣	balde	balde baldinho barril
🪤	ratoeira	armadilha atrair isca prender queijo ratoeira
🪥	escova de dentes	banheiro dental dentes escova escova de dentes higiene limpeza
🪦	lápide	cemitério descanse em paz lápide morto rip sepultura tumba túmulo
🪧	placa	aviso cartaz demonstração letreiro piquete placa protesto sinal
🪨	pedra	pedra pedregulho pesado rocha seixo sólido
🪩	globo de espelhos	balada boate bola brilho dança dançar discoteca espelhado espelho festa globo night
🪪	cartão de identificação	carta cartão carteira crachá credenciais documento habilitação identidade licença motorista RG segurança
🪫	pouca bateria	acabando bateria cansado descarregada eletrônico energia fim fraca pilha pouca sem
🪬	hamsá	amuleto Fátima guia hamsa hamsá mão Maria Miriam palma proteção sorte
🪭	leque dobrável	abanar arejar balançar calor dança flertar leque quente refrescar timidez
🪮	pente de cabelo	afro cabelo crespo pente pente garfo pentear retrô
🪯	khanda	Deg Tegh Fateh fé Khalsa khanda religião Sikh Sikhismo siquismo
🪰	mosca	animal apodrecendo doença inseto larva mosca mosca-varejeira praga varejeira
🪱	minhoca	anelídeo animal minhoca parasita verme
🪲	besouro	animal besouro bicho inseto
🪳	barata	animal barata baratas inseto nojento nojo praga
🪴	vaso com planta	casa chato decoração nutrir planta plantar samambaia sem utilidade vaso vaso com planta
🪵	madeira	lenha madeira madeira serrada tora tronco
🪶	pena	leve pássaro pena plumagem voo
🪷	lótus	beleza budismo calma flor flor de lótus hinduísmo Índia lótus paz pureza serenidade Vietnã
🪸	coral	coral mar mudança climática oceano recife
🪹	ninho vazio	aninhando galhos lar ninho ninho vazio passarinho pássaro
🪺	ninho com ovos	aninhando galhos lar ninho ninho com ovos ovo ovos passarinho pássaro
🪻	jacinto	arbusto bluebonnet flor flor-crânio-do-dragão jacinto lavanda lilás lupinus planta primavera roxo violeta
🪼	água-viva	água-viva ai animal aquário ferrão invertebrado mar marinha medusa oceano queimadura tentáculos
🪽	asa	angelical anjo asa ascender aviação celestial mitologia pássaro voando voar voar alto
🪾	árvore seca	árvore seca árvore sem folhas inverno seca
🪿	ganso	animal ave bobo ganso gansos grasno marreco pássaro pato
🫀	coração humano	anatomia batimento batimento cardíaco cardiologia centro coração coração humano coração vermelho órgão pulsação pulso s2
🫁	pulmões	anatomia espiração exalação inalação órgão pulmão pulmões respiração
🫂	pessoas se abraçando	abraçando abraço adeus amizade amor carinho conforto obrigado olá pessoas se abraçando
🫃	homem grávido	barriga cheia cheio comi demais excesso de peso gravidez grávido homem inchado pessoa
🫃🏻	homem grávido: pele clara	barriga cheia cheio comi demais excesso de peso gravidez grávido homem inchado pele clara pessoa
🫃🏼	homem grávido: pele morena clara	barriga cheia cheio comi demais excesso de peso gravidez grávido homem inchado pele morena clara pessoa
🫃🏽	homem grávido: pele morena	barriga cheia cheio comi demais excesso de peso gravidez grávido homem inchado pele morena pessoa
🫃🏾	homem grávido: pele morena escura	barriga cheia cheio comi demais excesso de peso gravidez grávido homem inchado pele morena escura pessoa
🫃🏿	homem grávido: pele escura	barriga cheia cheio comi demais excesso de peso gravidez grávido homem inchado pele escura pessoa
🫄	pessoa grávida	barriga cheia cheio comi demais excesso excesso de peso grávida gravidez inchada pessoa
🫄🏻	pessoa grávida: pele clara	barriga cheia cheio comi demais excesso excesso de peso grávida gravidez inchada pele clara pessoa
🫄🏼	pessoa grávida: pele morena clara	barriga cheia cheio comi demais excesso excesso de peso grávida gravidez inchada pele morena clara pessoa
🫄🏽	pessoa grávida: pele morena	barriga cheia cheio comi demais excesso excesso de peso grávida gravidez inchada pele morena pessoa
🫄🏾	pessoa grávida: pele morena escura	barriga cheia cheio comi demais excesso excesso de peso grávida gravidez inchada pele morena escura pessoa
🫄🏿	pessoa grávida: pele escura	barriga cheia cheio comi demais excesso excesso de peso grávida gravidez inchada pele escura pessoa
🫅	pessoa com coroa	coroa monarca nobre pessoa pessoa com coroa princesa príncipe rainha real realeza rei reino
🫅🏻	pessoa com coroa: pele clara	coroa monarca nobre pele clara pessoa pessoa com coroa princesa príncipe rainha real realeza rei reino
🫅🏼	pessoa com coroa: pele morena clara	coroa monarca nobre pele morena clara pessoa pessoa com coroa princesa príncipe rainha real realeza rei reino
🫅🏽	pessoa com coroa: pele morena	coroa monarca nobre pele morena pessoa pessoa com coroa princesa príncipe rainha real realeza rei reino
🫅🏾	pessoa com coroa: pele morena escura	coroa monarca nobre pele morena escura pessoa pessoa com coroa princesa príncipe rainha real realeza rei reino
🫅🏿	pessoa com coroa: pele escura	coroa monarca nobre pele escura pessoa pessoa com coroa princesa príncipe rainha real realeza rei reino
🫆	impressão digital	identidade impressão digital investigação forense segurança
🫈	criatura peluda	críptido EUA floresta gigante pé grande pé‑grande peludo sasquatch yeti
🫌	borboleta-monarca	esperança frágil inseto lagarta metamorfose migração mudança transformação
🫍	orca	baleia marinho oceano
🫎	alce	alce animal cervo chifres galhada mamífero rena
🫏	burro	animais animal asno burro jegue mamífero mula relinchar relincho teimosa teimoso
🫐	mirtilos	alimento azul baga blueberry comida fruta mirtilo mirtilos silvestre
🫑	pimentão	alimento capsicum comida pimenta pimentão pimentão verde vegetal
🫒	azeitona	alimento azeitona comida oliveira
🫓	pão sírio	alimento arepa comida lavash naan pão pão folha pão sírio pita
🫔	tamale	alimento comida enrolado mexicano milho pamonha tamale
🫕	fondue	alimento chocolate comida derretido fondue panela queijo suíço
🫖	bule	alimento bebida bule chá chaleira comida infusão
🫗	derramando líquido	acabou acidente água bebida copo derramar derrubar fim líquido ops pingar vazio
🫘	feijões	alimento comida feijão feijões grão legume
🫙	jarro	armazenar condimento conserva jarra jarro molho nada pote recipiente vazio vidro
🫚	gengibre	cerveja comida erva especiaria gengibre natural raiz saúde tempero
🫛	vagem	comida edamame ervilha feijão grão legume leguminosa pé de feijão vagem vegetal
🫜	tubérculo	beterraba legume nabo raiz tubérculo vegetal
🫝	picles	condimento conserva fermentar pepino picles problema salmoura
🫟	respingo	mancha pingo respingo tinta
🫠	rosto derretendo	calor derretendo derreter desaparecer dissolver envergonhada haha quente sarcasmo sarcástica vergonha
🫡	rosto saudando	boa sorte exército ok respeito saudação senhor sim tropa
🫢	rosto com olhos abertos e mão sobre a boca	assustada chocada descrença em choque espanto nossa omg passada quieta surpresa temor
🫣	rosto com olho espiando	cativada cativado envergonhada envergonhado esconder espiadinha espiando espiar olhar fixamente rosto com olho espiando smiley tímida tímido vergonha
🫤	rosto com boca diagonal	cético confusão decepção desapontado dúvida frustração indiferença inseguro meh tanto faz
🫥	rosto com linha pontilhada	deprimida desaparecer esconder escondido indiferença introvertido invisível meh tanto faz
🫦	mordendo o lábio	ansioso batom beijo flertar lábios medo mordida nervoso preocupação sedução sexy vontade
🫧	bolhas	água aquática aquático arroto bolha bolhas embaixo d’água flutuar limpo pérolas sabão
🫨	rosto tremendo	choque louco loucura meu deus pânico rosto surpresa susto terremoto tremendo vibração vibrar
🫩	rosto com olheiras	cansaço cansada cansado dorminhoco exausta exausto olheiras rosto com bolsas embaixo dos olhos rosto com olheiras
🫪	rosto distorcido	ansiedade chocado inchado pânico surpreso vulnerável
🫫	rosto rachando	decepção quebrar quebrar a cara resiliência revelação tensão transformação
🫯	nuvem de briga	briga debate desacordo discussão luta tumulto
🫰	mão com dedo indicador e polegar cruzados	<3 amor army caro coração dinheiro estalar k-pop kpop mão mão com dedo indicador e polegar cruzados
🫰🏻	mão com dedo indicador e polegar cruzados: pele clara	<3 amor army caro coração dinheiro estalar k-pop kpop mão mão com dedo indicador e polegar cruzados pele clara
🫰🏼	mão com dedo indicador e polegar cruzados: pele morena clara	<3 amor army caro coração dinheiro estalar k-pop kpop mão mão com dedo indicador e polegar cruzados pele morena clara
🫰🏽	mão com dedo indicador e polegar cruzados: pele morena	<3 amor army caro coração dinheiro estalar k-pop kpop mão mão com dedo indicador e polegar cruzados pele morena
🫰🏾	mão com dedo indicador e polegar cruzados: pele morena escura	<3 amor army caro coração dinheiro estalar k-pop kpop mão mão com dedo indicador e polegar cruzados pele morena escura
🫰🏿	mão com dedo indicador e polegar cruzados: pele escura	<3 amor army caro coração dinheiro estalar k-pop kpop mão mão com dedo indicador e polegar cruzados pele escura
🫱	mão para a direita	apertar aperto direita mão pegar segurar
🫱🏻	mão para a direita: pele clara	apertar aperto direita mão pegar pele clara segurar
🫱🏻‍🫲🏼	aperto de mãos: pele clara e pele morena clara	aperto aperto de mãos combinado cumprimento mãos pele clara pele morena clara
🫱🏻‍🫲🏽	aperto de mãos: pele clara e pele morena	aperto aperto de mãos combinado cumprimento mãos pele clara pele morena
🫱🏻‍🫲🏾	aperto de mãos: pele clara e pele morena escura	aperto aperto de mãos combinado cumprimento mãos pele clara pele morena escura
🫱🏻‍🫲🏿	aperto de mãos: pele clara e pele escura	aperto aperto de mãos combinado cumprimento mãos pele clara pele escura
🫱🏼	mão para a direita: pele morena clara	apertar aperto direita mão pegar pele morena clara segurar
🫱🏼‍🫲🏻	aperto de mãos: pele morena clara e pele clara	aperto aperto de mãos combinado cumprimento mãos pele clara pele morena clara
🫱🏼‍🫲🏽	aperto de mãos: pele morena clara e pele morena	aperto aperto de mãos combinado cumprimento mãos pele morena pele morena clara
🫱🏼‍🫲🏾	aperto de mãos: pele morena clara e pele morena escura	aperto aperto de mãos combinado cumprimento mãos pele morena clara pele morena escura
🫱🏼‍🫲🏿	aperto de mãos: pele morena clara e pele escura	aperto aperto de mãos combinado cumprimento mãos pele escura pele morena clara
🫱🏽	mão para a direita: pele morena	apertar aperto direita mão pegar pele morena segurar
🫱🏽‍🫲🏻	aperto de mãos: pele morena e pele clara	aperto aperto de mãos combinado cumprimento mãos pele clara pele morena
🫱🏽‍🫲🏼	aperto de mãos: pele morena e pele morena clara	aperto aperto de mãos combinado cumprimento mãos pele morena pele morena clara
🫱🏽‍🫲🏾	aperto de mãos: pele morena e pele morena escura	aperto aperto de mãos combinado cumprimento mãos pele morena pele morena escura
🫱🏽‍🫲🏿	aperto de mãos: pele morena e pele escura	aperto aperto de mãos combinado cumprimento mãos pele escura pele morena
🫱🏾	mão para a direita: pele morena escura	apertar aperto direita mão pegar pele morena escura segurar
🫱🏾‍🫲🏻	aperto de mãos: pele morena escura e pele clara	aperto aperto de mãos combinado cumprimento mãos pele clara pele morena escura
🫱🏾‍🫲🏼	aperto de mãos: pele morena escura e pele morena clara	aperto aperto de mãos combinado cumprimento mãos pele morena clara pele morena escura
🫱🏾‍🫲🏽	aperto de mãos: pele morena escura e pele morena	aperto aperto de mãos combinado cumprimento mãos pele morena pele morena escura
🫱🏾‍🫲🏿	aperto de mãos: pele morena escura e pele escura	aperto aperto de mãos combinado cumprimento mãos pele escura pele morena escura
🫱🏿	mão para a direita: pele escura	apertar aperto direita mão pegar pele escura segurar
🫱🏿‍🫲🏻	aperto de mãos: pele escura e pele clara	aperto aperto de mãos combinado cumprimento mãos pele clara pele escura
🫱🏿‍🫲🏼	aperto de mãos: pele escura e pele morena clara	aperto aperto de mãos combinado cumprimento mãos pele escura pele morena clara
🫱🏿‍🫲🏽	aperto de mãos: pele escura e pele morena	aperto aperto de mãos combinado cumprimento mãos pele escura pele morena
🫱🏿‍🫲🏾	aperto de mãos: pele escura e pele morena escura	aperto aperto de mãos combinado cumprimento mãos pele escura pele morena escura
🫲	mão para a esquerda	apertar esquerda mão pegar segurar
🫲🏻	mão para a esquerda: pele clara	apertar esquerda mão pegar pele clara segurar
🫲🏼	mão para a esquerda: pele morena clara	apertar esquerda mão pegar pele morena clara segurar
🫲🏽	mão para a esquerda: pele morena	apertar esquerda mão pegar pele morena segurar
🫲🏾	mão para a esquerda: pele morena escura	apertar esquerda mão pegar pele morena escura segurar
🫲🏿	mão para a esquerda: pele escura	apertar esquerda mão pegar pele escura segurar
🫳	mão com a palma para baixo	cair derrubar descartar mão mão com a palma para baixo pegar segurar soltar xô
🫳🏻	mão com a palma para baixo: pele clara	cair derrubar descartar mão mão com a palma para baixo pegar pele clara segurar soltar xô
🫳🏼	mão com a palma para baixo: pele morena clara	cair derrubar descartar mão mão com a palma para baixo pegar pele morena clara segurar soltar xô
🫳🏽	mão com a palma para baixo: pele morena	cair derrubar descartar mão mão com a palma para baixo pegar pele morena segurar soltar xô
🫳🏾	mão com a palma para baixo: pele morena escura	cair derrubar descartar mão mão com a palma para baixo pegar pele morena escura segurar soltar xô
🫳🏿	mão com a palma para baixo: pele escura	cair derrubar descartar mão mão com a palma para baixo pegar pele escura segurar soltar xô
🫴	mão com a palma para cima	acenar levantar mão mão com a palma para cima oferecer pegar segurar venha
🫴🏻	mão com a palma para cima: pele clara	acenar levantar mão mão com a palma para cima oferecer pegar pele clara segurar venha
🫴🏼	mão com a palma para cima: pele morena clara	acenar levantar mão mão com a palma para cima oferecer pegar pele morena clara segurar venha
🫴🏽	mão com a palma para cima: pele morena	acenar levantar mão mão com a palma para cima oferecer pegar pele morena segurar venha
🫴🏾	mão com a palma para cima: pele morena escura	acenar levantar mão mão com a palma para cima oferecer pegar pele morena escura segurar venha
🫴🏿	mão com a palma para cima: pele escura	acenar levantar mão mão com a palma para cima oferecer pegar pele escura segurar venha
🫵	indicador apontando para o visualizador	aí apontar cutucar dedo indicador indicador apontando para o visualizador mão tu você
🫵🏻	indicador apontando para o visualizador: pele clara	aí apontar cutucar dedo indicador indicador apontando para o visualizador mão pele clara tu você
🫵🏼	indicador apontando para o visualizador: pele morena clara	aí apontar cutucar dedo indicador indicador apontando para o visualizador mão pele morena clara tu você
🫵🏽	indicador apontando para o visualizador: pele morena	aí apontar cutucar dedo indicador indicador apontando para o visualizador mão pele morena tu você
🫵🏾	indicador apontando para o visualizador: pele morena escura	aí apontar cutucar dedo indicador indicador apontando para o visualizador mão pele morena escura tu você
🫵🏿	indicador apontando para o visualizador: pele escura	aí apontar cutucar dedo indicador indicador apontando para o visualizador mão pele escura tu você
🫶	mãos de coração	<3 amei amo você amor coração mão mãos mãos de coração te amo
🫶🏻	mãos de coração: pele clara	<3 amei amo você amor coração mão mãos mãos de coração pele clara te amo
🫶🏼	mãos de coração: pele morena clara	<3 amei amo você amor coração mão mãos mãos de coração pele morena clara te amo
🫶🏽	mãos de coração: pele morena	<3 amei amo você amor coração mão mãos mãos de coração pele morena te amo
🫶🏾	mãos de coração: pele morena escura	<3 amei amo você amor coração mão mãos mãos de coração pele morena escura te amo
🫶🏿	mãos de coração: pele escura	<3 amei amo você amor coração mão mãos mãos de coração pele escura te amo
🫷	mão empurrando para a esquerda	bate aqui bloquear empurrar esperar esquerda high five mão parar pausar recusar toca aqui
🫷🏻	mão empurrando para a esquerda: pele clara	bate aqui bloquear empurrar esperar esquerda high five mão parar pausar pele clara recusar toca aqui
🫷🏼	mão empurrando para a esquerda: pele morena clara	bate aqui bloquear empurrar esperar esquerda high five mão parar pausar pele morena clara recusar toca aqui
🫷🏽	mão empurrando para a esquerda: pele morena	bate aqui bloquear empurrar esperar esquerda high five mão parar pausar pele morena recusar toca aqui
🫷🏾	mão empurrando para a esquerda: pele morena escura	bate aqui bloquear empurrar esperar esquerda high five mão parar pausar pele morena escura recusar toca aqui
🫷🏿	mão empurrando para a esquerda: pele escura	bate aqui bloquear empurrar esperar esquerda high five mão parar pausar pele escura recusar toca aqui
🫸	mão empurrando para a direita	bate aqui bloquear direita empurrar esperar high five mão parar pausar recusar toca aqui
🫸🏻	mão empurrando para a direita: pele clara	bate aqui bloquear direita empurrar esperar high five mão parar pausar pele clara recusar toca aqui
🫸🏼	mão empurrando para a direita: pele morena clara	bate aqui bloquear direita empurrar esperar high five mão parar pausar pele morena clara recusar toca aqui
🫸🏽	mão empurrando para a direita: pele morena	bate aqui bloquear direita empurrar esperar high five mão parar pausar pele morena recusar toca aqui
🫸🏾	mão empurrando para a direita: pele morena escura	bate aqui bloquear direita empurrar esperar high five mão parar pausar pele morena escura recusar toca aqui
🫸🏿	mão empurrando para a direita: pele escura	bate aqui bloquear direita empurrar esperar high five mão parar pausar pele escura recusar toca aqui
🫹	sinal de polegar para a esquerda	apontar aquele aquilo esquerda essa esse esta este isso isto lado neutro
🫹🏻	sinal de polegar para a esquerda: pele clara	apontar aquele aquilo esquerda essa esse esta este isso isto lado neutro pele clara
🫹🏼	sinal de polegar para a esquerda: pele morena clara	apontar aquele aquilo esquerda essa esse esta este isso isto lado neutro pele morena clara
🫹🏽	sinal de polegar para a esquerda: pele morena	apontar aquele aquilo esquerda essa esse esta este isso isto lado neutro pele morena
🫹🏾	sinal de polegar para a esquerda: pele morena escura	apontar aquele aquilo esquerda essa esse esta este isso isto lado neutro pele morena escura
🫹🏿	sinal de polegar para a esquerda: pele escura	apontar aquele aquilo esquerda essa esse esta este isso isto lado neutro pele escura
🫺	sinal de polegar para a direita	apontar aquele aquilo direita essa esse esta este isso isto lado neutro
🫺🏻	sinal de polegar para a direita: pele clara	apontar aquele aquilo direita essa esse esta este isso isto lado neutro pele clara
🫺🏼	sinal de polegar para a direita: pele morena clara	apontar aquele aquilo direita essa esse esta este isso isto lado neutro pele morena clara
🫺🏽	sinal de polegar para a direita: pele morena	apontar aquele aquilo direita essa esse esta este isso isto lado neutro pele morena
🫺🏾	sinal de polegar para a direita: pele morena escura	apontar aquele aquilo direita essa esse esta este isso isto lado neutro pele morena escura
🫺🏿	sinal de polegar para a direita: pele escura	apontar aquele aquilo direita essa esse esta este isso isto lado neutro pele escura
"###;
