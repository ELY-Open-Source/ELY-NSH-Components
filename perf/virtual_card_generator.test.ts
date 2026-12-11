import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0517 VirtualCardGenerator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0517" } });
  await measure(app, "0517 VirtualCardGenerator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0517 VIRTUALCARDGENERATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
