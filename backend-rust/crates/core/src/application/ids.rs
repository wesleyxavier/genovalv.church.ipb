use std::rc::Rc;

use uuid::Uuid;

use super::ports::{ClockPort, IdPort, RandomPort};

/// UUID v7 a partir do relógio e do gerador aleatório injetados.
pub struct UuidV7Gen {
    pub clock: Rc<dyn ClockPort>,
    pub random: Rc<dyn RandomPort>,
}

impl IdPort for UuidV7Gen {
    fn uuid_v7(&self) -> Uuid {
        let millis = self.clock.now_utc().timestamp_millis().max(0) as u64;
        let mut rand = [0u8; 10];
        for (dst, src) in rand.iter_mut().zip(self.random.bytes(10)) {
            *dst = src;
        }
        uuid::Builder::from_unix_timestamp_millis(millis, &rand).into_uuid()
    }
}
