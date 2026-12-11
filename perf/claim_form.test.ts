import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0804 ClaimForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0804" } });
  await measure(app, "0804 ClaimForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0804 CLAIMFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
