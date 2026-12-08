import ts from 'typescript';

export function estadosAntesDeInicializar(codigo: string) {
  const archivo = ts.createSourceFile('vista.ts', codigo, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const programa = ts.createProgram([archivo.fileName], { noLib: true, noResolve: true }, {
    ...ts.createCompilerHost({}),
    getSourceFile: nombre => nombre === archivo.fileName ? archivo : undefined,
  });
  const tipos = programa.getTypeChecker();
  const estados = new Map<ts.Symbol, number>();
  for (const sentencia of archivo.statements) {
    if (!ts.isVariableStatement(sentencia)) continue;
    for (const variable of sentencia.declarationList.declarations) {
      if (!ts.isIdentifier(variable.name) || !variable.initializer || !ts.isCallExpression(variable.initializer)) continue;
      const llamada = variable.initializer.expression.getText(archivo);
      if (llamada !== '$state' && llamada !== '$state.raw') continue;
      const simbolo = tipos.getSymbolAtLocation(variable.name);
      if (simbolo) estados.set(simbolo, variable.end);
    }
  }

  const problemas: string[] = [];
  function revisar(nodo: ts.Node) {
    if (ts.isTypeNode(nodo)) return;
    if (ts.isFunctionLike(nodo)) {
      const padre = nodo.parent;
      // shortcut: revisa callbacks entregados a llamadas de montaje, sin seguir cuerpos de funciones externas.
      if (!ts.isCallExpression(padre)
        || ['$derived.by', '$effect', 'onMount', 'onDestroy'].includes(padre.expression.getText(archivo))) return;
    }
    if (ts.isIdentifier(nodo) && (!ts.isVariableDeclaration(nodo.parent) || nodo.parent.name !== nodo)) {
      const simbolo = tipos.getSymbolAtLocation(nodo);
      const inicializada = simbolo && estados.get(simbolo);
      if (inicializada !== undefined && nodo.getStart(archivo) < inicializada) {
        const { line } = archivo.getLineAndCharacterOfPosition(nodo.getStart(archivo));
        problemas.push(`${nodo.text} (línea ${line + 1})`);
      }
    }
    ts.forEachChild(nodo, revisar);
  }
  ts.forEachChild(archivo, revisar);
  return problemas;
}
