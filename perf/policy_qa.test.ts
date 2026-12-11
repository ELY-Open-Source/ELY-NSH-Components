import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2427 PolicyQa: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2427" } });
  await measure(app, "2427 PolicyQa mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2427 POLICYQA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
