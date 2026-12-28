//! What a pointer does on her (`src/interaction/touchGesture.ts`): a contact, a tap, a hold or a
//! stroke, and where. Only what is seen of it, nothing about why.

/// What of her it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    Hair,
    Face,
    Body,
    Accessory,
}

impl Region {
    pub fn name(self) -> &'static str {
        match self {
            Region::Hair => "hair",
            Region::Face => "face",
            Region::Body => "body",
            Region::Accessory => "accessory",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gesture {
    Contact,
    Hold,
    Stroke,
    Tap,
}

impl Gesture {
    pub fn name(self) -> &'static str {
        match self {
            Gesture::Contact => "contact",
            Gesture::Hold => "hold",
            Gesture::Stroke => "stroke",
            Gesture::Tap => "tap",
        }
    }

    /// Whether it goes on, as a hold or a stroke does.
    pub fn sustained(self) -> bool {
        matches!(self, Gesture::Hold | Gesture::Stroke)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Moment {
    Start,
    Update,
    End,
    Cancel,
}

/// The pointer at one moment: where, both ways in widths of her canvas, and on what of her.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub pointer: i64,
    pub at_ms: f64,
    pub x: f64,
    pub y: f64,
    pub region: Option<Region>,
}

/// What a contact has been so far.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    /// Which contact, counted from 1.
    pub id: u32,
    pub moment: Moment,
    pub gesture: Gesture,
    pub region: Region,
    pub duration_ms: f64,
    pub distance: f64,
    /// Canvas widths a second, smoothed.
    pub speed: f64,
    /// How many taps in a row, this one included if it is one.
    pub repeats: u32,
    pub x: f64,
    pub y: f64,
}

const HOLD_MS: f64 = 400.0;
const STROKE_AFTER_MS: f64 = 120.0;
const STROKE_DISTANCE: f64 = 0.12;
/// A tremor travels far without getting anywhere.
const STROKE_SPAN: f64 = 0.06;
const TAP_DISTANCE: f64 = 0.035;
const REPEAT_GAP_MS: f64 = 850.0;
const MOST_REPEATS: u32 = 8;
const SPEED_MS: f64 = 120.0;

#[derive(Debug, Clone, Copy)]
struct Contact {
    id: u32,
    since_ms: f64,
    last: Sample,
    region: Region,
    distance: f64,
    speed: f64,
    gesture: Gesture,
    least: [f64; 2],
    most: [f64; 2],
}

#[derive(Debug, Clone, Copy)]
struct Tap {
    at_ms: f64,
    region: Region,
    count: u32,
}

/// Follows one pointer on her.
#[derive(Debug, Clone, Default)]
pub struct Tracker {
    count: u32,
    contact: Option<Contact>,
    tapped: Option<Tap>,
}

impl Sample {
    fn valid(&self) -> bool {
        self.at_ms.is_finite() && self.at_ms >= 0.0 && self.x.is_finite() && self.y.is_finite()
    }
}

impl Tracker {
    /// The pointer goes down; nothing while another is, or off her.
    pub fn begin(&mut self, sample: Sample) -> Option<Observation> {
        let region = sample.region.filter(|_| self.contact.is_none() && sample.valid())?;
        let follows = |tap: &Tap| tap.region == region && (0.0..=REPEAT_GAP_MS).contains(&(sample.at_ms - tap.at_ms));
        self.tapped = self.tapped.filter(follows);
        self.count += 1;
        let contact = Contact {
            id: self.count,
            since_ms: sample.at_ms,
            last: sample,
            region,
            distance: 0.0,
            speed: 0.0,
            gesture: Gesture::Contact,
            least: [sample.x, sample.y],
            most: [sample.x, sample.y],
        };
        self.contact = Some(contact);
        Some(self.observed(&contact, Moment::Start))
    }

    /// It is now there; off her, the contact is called off.
    pub fn update(&mut self, sample: Sample) -> Option<Observation> {
        let mut contact = self.goes_on(&sample)?;
        let Some(region) = sample.region else {
            return self.cancel(sample.at_ms);
        };
        let elapsed = sample.at_ms - contact.last.at_ms;
        // The same moment again makes neither speed nor distance.
        if elapsed == 0.0 {
            return None;
        }
        let moved = (sample.x - contact.last.x).hypot(sample.y - contact.last.y);
        contact.distance += moved;
        contact.speed += (moved / (elapsed / 1000.0) - contact.speed) * -(-elapsed / SPEED_MS).exp_m1();
        if contact.region != region {
            self.tapped = None;
        }
        contact.region = region;
        contact.last = sample;
        for (axis, at) in [sample.x, sample.y].into_iter().enumerate() {
            contact.least[axis] = contact.least[axis].min(at);
            contact.most[axis] = contact.most[axis].max(at);
        }
        let lasted = sample.at_ms - contact.since_ms;
        let span = (contact.most[0] - contact.least[0]).hypot(contact.most[1] - contact.least[1]);
        if lasted >= STROKE_AFTER_MS && contact.distance >= STROKE_DISTANCE && span >= STROKE_SPAN {
            contact.gesture = Gesture::Stroke;
        } else if lasted >= HOLD_MS {
            contact.gesture = Gesture::Hold;
        }
        self.contact = Some(contact);
        Some(self.observed(&contact, Moment::Update))
    }

    /// It is lifted.
    pub fn end(&mut self, sample: Sample) -> Option<Observation> {
        self.goes_on(&sample)?;
        if let Some(update) = self.update(sample).filter(|update| update.moment == Moment::Cancel) {
            return Some(update);
        }
        let mut contact = self.contact.take()?;
        self.tapped = if sample.at_ms - contact.since_ms < HOLD_MS && contact.distance <= TAP_DISTANCE {
            contact.gesture = Gesture::Tap;
            let follows =
                |tap: &Tap| tap.region == contact.region && (0.0..=REPEAT_GAP_MS).contains(&(sample.at_ms - tap.at_ms));
            let count = self
                .tapped
                .filter(follows)
                .map_or(1, |tap| MOST_REPEATS.min(tap.count + 1));
            Some(Tap {
                at_ms: sample.at_ms,
                region: contact.region,
                count,
            })
        } else {
            None
        };
        Some(self.observed(&contact, Moment::End))
    }

    /// It is called off, and with it any taps before.
    pub fn cancel(&mut self, at_ms: f64) -> Option<Observation> {
        let mut contact = self.contact.take()?;
        if at_ms.is_finite() {
            contact.last.at_ms = contact.last.at_ms.max(at_ms);
        }
        let observation = self.observed(&contact, Moment::Cancel);
        self.tapped = None;
        Some(observation)
    }

    /// The contact `sample` goes on with.
    fn goes_on(&self, sample: &Sample) -> Option<Contact> {
        self.contact.filter(|contact| {
            sample.valid() && sample.pointer == contact.last.pointer && sample.at_ms >= contact.last.at_ms
        })
    }

    fn observed(&self, contact: &Contact, moment: Moment) -> Observation {
        let alone = u32::from(contact.gesture == Gesture::Tap);
        Observation {
            id: contact.id,
            moment,
            gesture: contact.gesture,
            region: contact.region,
            duration_ms: contact.last.at_ms - contact.since_ms,
            distance: contact.distance,
            speed: contact.speed,
            repeats: self.tapped.map_or(alone, |tap| tap.count),
            x: contact.last.x,
            y: contact.last.y,
        }
    }
}
