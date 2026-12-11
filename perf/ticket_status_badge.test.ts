import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1147 TicketStatusBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1147" } });
  await measure(app, "1147 TicketStatusBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1147 TICKETSTATUSBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
