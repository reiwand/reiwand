use crate::playlist::{Order, Playlist, Share};
use crate::state::permute;

struct Lane {
    first: usize,
    share: Share,
    at: usize,
}

fn lanes(playlist: &Playlist) -> Vec<Lane> {
    let mut first = 0;
    let mut lanes = Vec::new();
    for (at, share) in playlist.shares.iter().enumerate() {
        if share.len > 0 && share.weight > 0 {
            lanes.push(Lane { first, share: *share, at });
        }
        first += share.len;
    }
    lanes
}

fn rounds(lanes: &[Lane]) -> usize {
    lanes.iter().map(|lane| lane.share.len.div_ceil(lane.share.weight as usize)).max().unwrap_or(0)
}

fn pattern(lanes: &[Lane]) -> Vec<usize> {
    let total: i64 = lanes.iter().map(|lane| i64::from(lane.share.weight)).sum();
    let mut credit = vec![0_i64; lanes.len()];
    (0..total)
        .map(|_| {
            credit.iter_mut().zip(lanes).for_each(|(c, lane)| *c += i64::from(lane.share.weight));
            let best = (0..lanes.len()).max_by_key(|i| (credit[*i], std::cmp::Reverse(*i))).unwrap_or(0);
            credit[best] -= total;
            best
        })
        .collect()
}

pub(crate) fn turns(playlist: &Playlist) -> usize {
    let lanes = lanes(playlist);
    let total: usize = lanes.iter().map(|lane| lane.share.weight as usize).sum();
    total * rounds(&lanes)
}

fn place(lanes: &[Lane], pattern: &[usize], cycle: u32, position: usize) -> (usize, usize, usize) {
    let (round, rest) = (position / pattern.len(), position % pattern.len());
    let lane = &lanes[pattern[rest]];
    let weight = lane.share.weight as usize;
    let before = pattern[..rest].iter().filter(|l| **l == pattern[rest]).count();
    let turn = cycle as usize * weight * rounds(lanes) + round * weight + before;
    (pattern[rest], turn / lane.share.len, turn % lane.share.len)
}

pub(crate) fn slot(playlist: &Playlist, seed: u32, cycle: u32, position: usize) -> usize {
    let lanes = lanes(playlist);
    let (lane, pass, at) = place(&lanes, &pattern(&lanes), cycle, position);
    lanes[lane].first + order(playlist.order, seed, &lanes[lane], pass)[at]
}

pub(crate) fn find(playlist: &Playlist, seed: u32, cycle: u32, index: usize) -> Option<usize> {
    let lanes = lanes(playlist);
    let pattern = pattern(&lanes);
    let target = lanes.iter().position(|l| (l.first..l.first + l.share.len).contains(&index))?;
    let mut cached: Option<(usize, Vec<usize>)> = None;
    (0..turns(playlist)).find(|position| {
        if pattern[position % pattern.len()] != target {
            return false;
        }
        let (lane, pass, at) = place(&lanes, &pattern, cycle, *position);
        if cached.as_ref().is_none_or(|(p, _)| *p != pass) {
            cached = Some((pass, order(playlist.order, seed, &lanes[lane], pass)));
        }
        cached.as_ref().is_some_and(|(_, list)| lanes[lane].first + list[at] == index)
    })
}

fn order(order: Order, seed: u32, lane: &Lane, pass: usize) -> Vec<usize> {
    let len = lane.share.len;
    if order == Order::Sequential {
        return (0..len).collect();
    }
    let key = |pass: usize| (u64::from(seed) << 32) ^ ((lane.at as u64) << 56) ^ pass as u64;
    let mut list = permute(key(pass), len);
    if len > 2 && pass > 0 && list[0] == permute(key(pass - 1), len)[len - 1] {
        list.swap(0, 1);
    }
    list
}
