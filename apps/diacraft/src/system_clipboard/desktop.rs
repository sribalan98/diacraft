//! The desktop's clipboard, over a service of `diacraft-clipboard`.

use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, ClipboardError, Item, Pending, Service, WRITE_BUDGET};
use diacraft_ui_egui::system_clipboard::{
    Listed, OneRead, PasteFormat, PendingAnswer, PendingOffer, Put, Snapshot, Wake, list_formats, list_paste_formats, read_format, read_offer,
};

use super::{Answering, Known, Reading, Ready, Writing, offer_of, said};

/// The longest the window waits for the system clipboard to take an item before it lets the write go on.
pub const PUT_WAIT: Duration = Duration::from_millis(100);

/// How long a read of the system clipboard may take on the service's thread.
pub const READ_BUDGET: Duration = Duration::from_secs(3);

/// How often the window looks whether a write it waits [`PUT_WAIT`] for has ended.
const LOOK_EVERY: Duration = Duration::from_millis(2);

/// The desktop's clipboard, over a service of `diacraft-clipboard`.
pub struct Desktop {
    service: Service,
}

impl Desktop {
    /// The adapter over `service`.
    pub fn new(service: Service) -> Desktop {
        Desktop { service }
    }

    /// The adapter over this machine's clipboard, or why there is no thread for one. The system's client is opened at the first copy.
    pub fn system() -> Result<Desktop, ClipboardError> {
        Service::system().map(Desktop::new)
    }

    /// Starts `work` on the service's read thread, within [`READ_BUDGET`]: the pending answer, or why it could not start.
    fn start<T: Send + 'static>(
        &mut self,
        wake: Wake,
        work: impl FnOnce(&mut dyn Backend, Instant) -> T + Send + 'static,
    ) -> Result<Pending<T>, ClipboardError> {
        self.service.start(READ_BUDGET, wake, move |client, deadline| Ok(work(client, deadline)))
    }
}

impl diacraft_ui_egui::SystemClipboard for Desktop {
    fn put(&mut self, item: Item, wake: Wake) -> Put {
        let mut pending = match self.service.start(WRITE_BUDGET, wake, move |client, deadline| client.write(item, deadline)) {
            Ok(pending) => pending,
            Err(why) => return Put::Failed(why.to_string()),
        };
        let until = Instant::now() + PUT_WAIT;
        loop {
            match pending.poll().map(said) {
                Some(Ok(written)) => return Put::Done(written),
                Some(Err(why)) => return Put::Failed(why),
                None if Instant::now() >= until => return Put::Running(Box::new(Writing(pending))),
                None => std::thread::sleep(LOOK_EVERY),
            }
        }
    }

    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>> {
        let started = self.start(wake, move |client, deadline| read_offer(client, trust_own, deadline));
        Some(match started {
            Ok(pending) => Box::new(Reading(pending)),
            Err(why) => Box::new(Ready(Some(offer_of(why)))),
        })
    }

    fn lists_formats(&self) -> bool {
        true
    }

    fn list_formats(&mut self, wake: Wake) -> Option<Box<dyn PendingAnswer<Result<Listed, String>>>> {
        let started = self.start(wake, move |client, deadline| list_formats(client, deadline));
        Some(match started {
            Ok(pending) => Box::new(Answering(pending, unlisted)),
            Err(why) => Box::new(Known(Some(unlisted(why)))),
        })
    }

    fn list_paste_formats(&mut self, wake: Wake) -> Option<Box<dyn PendingAnswer<Result<Listed, String>>>> {
        let started = self.start(wake, move |client, deadline| list_paste_formats(client, deadline));
        Some(match started {
            Ok(pending) => Box::new(Answering(pending, unlisted)),
            Err(why) => Box::new(Known(Some(unlisted(why)))),
        })
    }

    fn read_format(&mut self, format: PasteFormat, snapshot: Option<Snapshot>, wake: Wake) -> Option<Box<dyn PendingAnswer<OneRead>>> {
        let started = self.start(wake, move |client, deadline| read_format(client, format, snapshot.as_ref(), deadline));
        Some(match started {
            Ok(pending) => Box::new(Answering(pending, unread)),
            Err(why) => Box::new(Known(Some(unread(why)))),
        })
    }
}

/// A list that could not be made, in words.
fn unlisted(why: ClipboardError) -> Result<Listed, String> {
    Err(why.to_string())
}

/// A read of one format that could not be made, as a read.
fn unread(why: ClipboardError) -> OneRead {
    OneRead::Read(offer_of(why))
}
