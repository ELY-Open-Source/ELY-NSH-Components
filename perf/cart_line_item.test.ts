import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0628 CartLineItem: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0628" } });
  await measure(app, "0628 CartLineItem mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0628 CARTLINEITEM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
