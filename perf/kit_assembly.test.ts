import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0756 KitAssembly: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0756" } });
  await measure(app, "0756 KitAssembly theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
