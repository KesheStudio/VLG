const vscode = require('vscode');
const path = require('path');
const { LanguageClient } = require('vscode-languageclient/node');
let client;
function activate(context) {
  const serverModule = context.asAbsolutePath(path.join('server', 'server.js'));
  const serverOptions = { run: { module: serverModule, transport: 1 }, debug: { module: serverModule, transport: 1, options: { execArgv: ['--nolazy', '--inspect=6009'] } } };
  const clientOptions = { documentSelector: [{ scheme: 'file', language: 'rjs' }], synchronize: { fileEvents: vscode.workspace.createFileSystemWatcher('**/*.rjs') } };
  client = new LanguageClient('rjsLanguageServer', 'RJS Language Server', serverOptions, clientOptions);
  context.subscriptions.push(client);
  context.subscriptions.push(vscode.commands.registerCommand('rjs.validateDocument', async () => {
    const doc = vscode.window.activeTextEditor?.document;
    if (doc?.languageId === 'rjs') { await client.sendRequest('rjs/validate', { uri: doc.uri.toString() }); vscode.window.showInformationMessage('RJS 检查完成'); }
  }));
  client.start();
}
function deactivate() { return client?.stop(); }
module.exports = { activate, deactivate };
