import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0541 RefundRequestForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0541" } });
  await measure(app, "0541 RefundRequestForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0541 REFUNDREQUESTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
