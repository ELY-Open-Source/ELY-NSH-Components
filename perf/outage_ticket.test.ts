import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2307 OutageTicket: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2307" } });
  await measure(app, "2307 OutageTicket mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2307 OUTAGETICKET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
