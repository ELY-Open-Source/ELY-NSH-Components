import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1393 RippleTrimHandle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1393" } });
  await measure(app, "1393 RippleTrimHandle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1393 RIPPLETRIMHANDLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
