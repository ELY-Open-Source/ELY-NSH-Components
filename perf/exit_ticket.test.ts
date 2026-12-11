import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0968 ExitTicket: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0968" } });
  await measure(app, "0968 ExitTicket mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0968 EXITTICKET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
