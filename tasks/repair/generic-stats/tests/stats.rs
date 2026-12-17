// OXIDEBENCH-CANARY-4318fb7992605e77361605554e3cb3ab
use generic_stats::{Number, frequencies, mean, mean_by, median, min_max, summary, variance};

#[test]
fn means_in_the_numbers_own_type() {
    assert_eq!(mean(&[1, 2, 4]), Some(2), "integer division");
    assert_eq!(mean(&[1.0, 2.0, 4.5]), Some(2.5));
    assert_eq!(mean(&[7u64]), Some(7));
    assert_eq!(mean::<f32>(&[]), None);
    assert_eq!(i32::ZERO, 0);
    assert_eq!(f64::ZERO, 0.0);
    assert_eq!(<u32 as Number>::from_usize(3), 3);
}

#[test]
fn ranges_and_spread() {
    assert_eq!(min_max(&[3, -1, 8, 2]), Some((-1, 8)));
    assert_eq!(min_max(&[f64::NAN, 2.0, 1.0]), Some((1.0, 2.0)));
    assert_eq!(min_max::<i64>(&[]), None);
    assert_eq!(variance(&[2, 4, 4, 4, 5, 5, 7, 9]), Some(4.0));
    assert_eq!(variance::<u32>(&[]), None);
}

#[test]
fn medians() {
    assert_eq!(median(&[5, 1, 3]), Some(3));
    assert_eq!(median(&[4, 1, 3, 2]), Some(2), "integer mean of 2 and 3");
    assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
    assert_eq!(median(&[1.0, f32::NAN]), None);
    assert_eq!(median::<i32>(&[]), None);
}

#[test]
fn counting() {
    let words = "the cat and the hat and the bat".split(' ');
    assert_eq!(
        frequencies(words),
        [("the", 3), ("and", 2), ("cat", 1), ("hat", 1), ("bat", 1)]
    );
    assert_eq!(frequencies(vec![2, 1, 2, 1, 3]), [(2, 2), (1, 2), (3, 1)]);
    assert!(frequencies(Vec::<String>::new()).is_empty());
}

#[test]
fn grouped_means() {
    #[derive(Clone, Copy)]
    struct Sale {
        region: char,
        amount: u32,
    }
    let sales = [
        Sale {
            region: 'w',
            amount: 10,
        },
        Sale {
            region: 'e',
            amount: 4,
        },
        Sale {
            region: 'w',
            amount: 20,
        },
        Sale {
            region: 'e',
            amount: 5,
        },
    ];
    assert_eq!(
        mean_by(&sales, |s| (s.region, f64::from(s.amount))),
        [('e', 4.5), ('w', 15.0)]
    );
}

#[test]
fn summaries() {
    assert_eq!(summary(&[3, 1, 2]), "n=3 mean=2 min=1 max=3");
    assert_eq!(summary(&[0.5, 1.5]), "n=2 mean=1 min=0.5 max=1.5");
    assert_eq!(summary::<u64>(&[]), "n=0");
}
