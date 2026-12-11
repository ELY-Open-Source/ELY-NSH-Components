import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0163 NavBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0163" } });
  await measure(app, "0163 NavBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0163 NAVBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
