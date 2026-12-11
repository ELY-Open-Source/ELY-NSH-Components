import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0947 Glossary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0947" } });
  await measure(app, "0947 Glossary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0947 GLOSSARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
