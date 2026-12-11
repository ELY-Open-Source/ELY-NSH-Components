import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0897 RefillRequest: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0897" } });
  await measure(app, "0897 RefillRequest mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0897 REFILLREQUEST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
