const std = @import("std");

pub fn run(allocator: std.mem.Allocator, input: []const u8) !void {
    std.debug.print("Running day FOUR\n", .{});
    try p1(allocator, input);
    try p2(allocator, input);
}

const Range = struct {
    lower: u64,
    upper: u64,
};

fn p1(allocator: std.mem.Allocator, input: []const u8) !void {
    const parsed_input = try parse_input(allocator, input);
    var ranges = parsed_input.ranges;
    var items = parsed_input.items;

    defer ranges.deinit(allocator);
    defer items.deinit(allocator);

    var fresh: u32 = 0;
    for (items.items) |i| {
        for (ranges.items) |r| {
            // std.debug.print("{d} ({d} {d})\n", .{ i, r.lower, r.upper });
            if (i >= r.lower and i <= r.upper) {
                fresh += 1;
                break;
            }
        }
    }
    std.debug.print("pt1: {d}\n", .{fresh});
}
fn p2(allocator: std.mem.Allocator, input: []const u8) !void {
    const parsed_input = try parse_input(allocator, input);
    var ranges = parsed_input.ranges;
    var items = parsed_input.items;

    defer ranges.deinit(allocator);
    defer items.deinit(allocator);

    // merge the ranges
    // if a bound falls in a range, ignore it
    // if a bound is less than a range, extend the range lower
    // if a bound is more than a range's max, extend the range to be higher
    var merged_ranges = try std.ArrayList(Range).initCapacity(allocator, 20);
    defer merged_ranges.deinit(allocator);
    for (ranges.items) |r| {
        std.debug.print("{}\n", .{r});

        //There's a problem where
        // 10-14
        // 16-20
        // 12-18
        // should become the range 10-20
        // It doesn't because 10-14 is added, then 16-20. Since they don't overlap, they aren't merged. When 12-18 is added, it's merged with 10-14, because
        // it was first, but doesn't get merged with 16-20

        // Use numberline of sorts?
        // Keep track of a list of L's and R's? --> no because you don't know for certain what the bound pairs are


        // linked list that tracks a number line. odd indices are lower, evens are highers. 
        // auto sorts. allows you to check if the range your testing pushes into the next range or not

        var found = false;
        for (0..merged_ranges.items.len) |i| {
            var m = merged_ranges.items[i];
            std.debug.print("  {}\n", .{m});
            // extend up
            if ((r.lower > m.lower and r.lower < m.upper) and r.upper > m.upper) {
                m.upper = r.upper;
                found = true;
            }
            // extend down
            if (r.lower < m.lower and r.upper < m.upper and r.upper > m.lower) {
                m.lower = r.lower;
                found = true;
            }
            // envelope
            if (r.lower < m.lower and r.upper > m.upper) {
                m.lower = r.lower;
                m.upper = r.upper;
                found = true;
            }

            //
            if (found) {
                merged_ranges.items[i] = m;
                break;
            }
        }
        if (!found) {
            try merged_ranges.append(allocator, r);
        }
        std.debug.print("\n", .{});
    }

    std.debug.print("\n", .{});
    var fresh: u64 = 0;
    for (merged_ranges.items) |r| {
        fresh += r.upper - r.lower + 1;
        std.debug.print("{}\n", .{r});
    }
    std.debug.print("pt2: {d}\n", .{fresh});
}

fn parse_input(allocator: std.mem.Allocator, input: []const u8) !struct { ranges: std.ArrayList(Range), items: std.ArrayList(u64) } {
    var iter = std.mem.splitScalar(u8, input, '\n');
    var ranges = try std.ArrayList(Range).initCapacity(allocator, 150);
    var items = try std.ArrayList(u64).initCapacity(allocator, 500);

    var is_ranges = true;
    while (iter.next()) |line| {
        if (line.len == 0) {
            is_ranges = false;
            continue;
        }

        if (is_ranges) {
            var ri = std.mem.splitScalar(u8, line, '-');
            const lower = try std.fmt.parseInt(u64, ri.next().?, 0);
            const upper = try std.fmt.parseInt(u64, ri.next().?, 0);
            try ranges.append(allocator, .{ .lower = lower, .upper = upper });
        } else {
            const x = try std.fmt.parseInt(u64, line, 0);
            try items.append(allocator, x);
        }
    }
    // std.debug.print("{d}\n", .{ranges.items.len});
    // std.debug.print("{d}\n", .{items.items.len});
    return .{ .ranges = ranges, .items = items };
}

// fn a() void {
//     const x = try std.Thread.getCpuCount();
//     std.debug.print("{d}\n", .{x});
//     const t = try std.Thread.spawn(.{}, a, .{});
//     t.join();
//     std.debug.print("Hello from thread!\n", .{});
// }
