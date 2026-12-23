//! Заказы и отчёты ярмарки.

#[allow(unused_imports)]
use crate::*;
use std::collections::BTreeMap;

/// Заказ ярмарки: кто, что, сколько и почём за штуку.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub customer: String,
    pub item: String,
    pub quantity: u32,
    pub price_each: Grosh,
}

impl Order {
    /// Стоимость заказа целиком.
    pub fn cost(&self) -> Grosh {
        self.price_each * self.quantity
    }
}

/// Очередь заказов: итератор, который отдаёт заказы по одному, первым пришёл, первым ушёл.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrderQueue {
    orders: std::collections::VecDeque<Order>,
}

impl OrderQueue {
    pub fn new() -> Self {
        OrderQueue::default()
    }

    pub fn push(&mut self, order: Order) {
        self.orders.push_back(order);
    }

    pub fn len(&self) -> usize {
        self.orders.len()
    }

    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }
}

impl Iterator for OrderQueue {
    type Item = Order;

    fn next(&mut self) -> Option<Order> {
        self.orders.pop_front()
    }
}

/// Выручка по всем заказам.
pub fn revenue(orders: &[Order]) -> Grosh {
    orders
        .iter()
        .map(Order::cost)
        .fold(Grosh(0), |sum, cost| sum + cost)
}

/// Кто потратил больше всех; из равных первый по алфавиту.
pub fn best_customer(orders: &[Order]) -> Option<String> {
    let mut spent: BTreeMap<&str, Grosh> = BTreeMap::new();
    for order in orders {
        *spent.entry(order.customer.as_str()).or_default() += order.cost();
    }
    spent
        .into_iter()
        .fold(
            None,
            |best: Option<(&str, Grosh)>, (customer, total)| match best {
                Some((_, most)) if total <= most => best,
                _ => Some((customer, total)),
            },
        )
        .map(|(customer, _)| customer.to_string())
}

/// Сколько штук каждого изделия продано, по алфавиту.
pub fn items_sold(orders: &[Order]) -> BTreeMap<String, u32> {
    let mut sold = BTreeMap::new();
    for order in orders {
        *sold.entry(order.item.clone()).or_insert(0) += order.quantity;
    }
    sold
}

/// Заказы не меньше `min` штук, в том же порядке.
pub fn big_orders(orders: &[Order], min: u32) -> Vec<&Order> {
    orders
        .iter()
        .filter(|order| order.quantity >= min)
        .collect()
}
