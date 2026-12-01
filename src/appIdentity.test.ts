import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import path from "node:path";

/**
 * Identidade independente do fork. O instalador, o identificador Tauri e a
 * entrada de autostart não podem colidir com o MultiAlt original: o usuário
 * deve poder manter os dois instalados e alternar sem perder configurações.
 */
const CONFIG = path.resolve(__dirname, "..", "src-tauri", "tauri.conf.json");
const config = JSON.parse(readFileSync(CONFIG, "utf8"));

describe("identidade do app no instalador", () => {
  it("não carrega o nome do autor original", () => {
    expect(config.identifier).not.toMatch(/niccdev/i);
    expect(JSON.stringify(config.bundle ?? {})).not.toMatch(/niccdev/i);
  });

  it("declara o fornecedor explicitamente", () => {
    // Deixar em branco devolve o problema: o Tauri volta a derivar o nome do
    // fabricante do identificador.
    expect(config.bundle?.publisher).toBeTruthy();
  });

  it("usa o identificador deste projeto", () => {
    expect(config.identifier).toBe("org.multialt.unlocked");
  });
});

/**
 * O fork tem sua própria identidade de instalação. Não compartilhar o
 * upgrade code nem a entrada de autostart com o aplicativo upstream.
 */
describe("troca de nome sem quebrar quem já instalou", () => {
  it("o produto se chama MultiAlt Unlocked", () => {
    expect(config.productName).toBe("MultiAlt Unlocked");
  });

  it("o MSI tem um código de atualização próprio", () => {
    expect(config.bundle?.windows?.wix?.upgradeCode).toBe("8a5c1e20-7b6d-4c93-a2f1-5e8d9b0c6a42");
    expect(config.bundle?.windows?.wix?.upgradeCode).not.toBe("ea97e4e5-4634-554b-8c91-822b0b369761");
  });

  it("a entrada de iniciar com o Windows usa o nome deste fork", () => {
    const lib = readFileSync(path.resolve(__dirname, "..", "src-tauri", "src", "lib.rs"), "utf8");
    expect(lib).toMatch(/\.app_name\("MultiAlt Unlocked"\)/);
    expect(lib).not.toMatch(/\.app_name\("Roblox Account Manager"\)/);
  });
});

describe("instalador do fork não altera o app upstream", () => {
  const wxs = readFileSync(path.resolve(__dirname, "..", "src-tauri", "wix-peruser.wxs"), "utf8");

  it("não remove atalhos, pastas ou registros do Roblox Account Manager original", () => {
    expect(wxs).not.toContain("LegacyNameCleanup");
    expect(wxs).not.toContain("Roblox Account Manager");
    expect(wxs).not.toContain("LEGACYNAMEINSTALLED");
  });

  it("só recria atalhos numa instalação nova, não numa atualização do fork", () => {
    expect(wxs).toContain("<CreateShortcuts>NOT WIX_UPGRADE_DETECTED</CreateShortcuts>");
  });
});

/**
 * Ícone em branco na barra de tarefas depois da atualização 0.1.9 → 0.1.10
 * (03/10/2026): o atalho do Menu Iniciar apontava para o `ProductIcon`, que o
 * Windows Installer guarda numa pasta com o código do produto — e o código
 * muda a cada versão. Como a atualização mantém os atalhos (para o ícone da
 * área de trabalho não mudar de lugar), o atalho ficava apontando para um
 * ícone apagado, e a barra de tarefas (que usa o atalho com o mesmo AppUserModel.ID)
 * mostrava o ícone genérico. O atalho tem de tirar o ícone do próprio executável.
 */
describe("atalho do Menu Iniciar sobrevive à atualização", () => {
  const wxs = readFileSync(path.resolve(__dirname, "..", "src-tauri", "wix-peruser.wxs"), "utf8");
  const startMenu = wxs.slice(wxs.indexOf('<Shortcut Id="ApplicationStartMenuShortcut"'));
  const shortcutTag = startMenu.slice(0, startMenu.indexOf(">"));

  it("não usa o ícone guardado por versão do instalador", () => {
    expect(shortcutTag).not.toMatch(/Icon="ProductIcon"/);
  });

  it("continua com o AppUserModel.ID do app", () => {
    expect(startMenu.slice(0, startMenu.indexOf("</Shortcut>"))).toMatch(/System\.AppUserModel\.ID/);
  });
});
