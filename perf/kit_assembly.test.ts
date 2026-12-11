import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0756 KitAssembly: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0756" } });
  await measure(app, "0756 KitAssembly mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0756 KITASSEMBLY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
