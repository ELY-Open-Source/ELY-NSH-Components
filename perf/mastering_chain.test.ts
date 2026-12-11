import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1382 MasteringChain: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1382" } });
  await measure(app, "1382 MasteringChain mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1382 MASTERINGCHAIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
