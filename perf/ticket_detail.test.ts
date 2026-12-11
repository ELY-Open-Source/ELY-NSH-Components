import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1146 TicketDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1146" } });
  await measure(app, "1146 TicketDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1146 TICKETDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
