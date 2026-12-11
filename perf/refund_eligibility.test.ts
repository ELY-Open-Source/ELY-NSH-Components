import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2163 RefundEligibility: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2163" } });
  await measure(app, "2163 RefundEligibility mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2163 REFUNDELIGIBILITY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
