#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__EventData() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__EventData__init(msg: *mut EventData) -> bool;
    fn fzsd_rm_interfaces__msg__EventData__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<EventData>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__EventData__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<EventData>);
    fn fzsd_rm_interfaces__msg__EventData__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<EventData>, out_seq: *mut rosidl_runtime_rs::Sequence<EventData>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__EventData
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for referee system (V1.6.4 0x0101)

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct EventData {
    /// 己方补给站前补血点的占领状态，1 为已占领
    pub supply_station_front: u8,

    /// 己方补给站内部补血点的占领状态，1 为已占领
    pub supply_station_internal: u8,

    /// 己方补给区的占领状态，1 为已占领
    pub supply_zone: u8,

    /// 中心增益点的占领情况，
    /// 0 为未被占领，1 为被己方占领，2 为被对方占领，3 为被双方占领（仅 RMUL 适用）
    pub center_gain_zone: u8,

    /// 己方小能量机关的激活状态，1 为已激活
    pub small_energy: u8,

    /// 己方大能量机关的激活状态，1 为已激活
    pub big_energy: u8,

    /// 己方环形高地的占领状态，1 为被己方占领，2 为被对方占领
    pub circular_highland: u8,

    /// 己方 3 号梯形高地的占领状态，1 为被己方占领，2 为被对方占领
    pub trapezoidal_highland_3: u8,

    /// 己方 4 号梯形高地的占领状态，1 为被己方占领，2 为被对方占领
    pub trapezoidal_highland_4: u8,

    /// 己方基地虚拟护盾的剩余值百分比（四舍五入，保留整数）
    pub base_virtual_shield_remaining: u8,

}

impl EventData {
    /// Constants for the occupation and activation states
    /// Not occupied or not activated
    pub const UNOCCUPIED: u8 = 0;

    /// Occupied or activated by friendly side
    pub const OCCUPIED_FRIEND: u8 = 1;

    /// Occupied or activated by enemy side
    pub const OCCUPIED_ENEMY: u8 = 2;

    /// Occupied or activated by both sides
    pub const OCCUPIED_BOTH: u8 = 3;

}


impl Default for EventData {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__EventData__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__EventData__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for EventData {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__EventData__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__EventData__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__EventData__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for EventData {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for EventData where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/EventData";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__EventData() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__GameRobotHP() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__GameRobotHP__init(msg: *mut GameRobotHP) -> bool;
    fn fzsd_rm_interfaces__msg__GameRobotHP__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GameRobotHP>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__GameRobotHP__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GameRobotHP>);
    fn fzsd_rm_interfaces__msg__GameRobotHP__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GameRobotHP>, out_seq: *mut rosidl_runtime_rs::Sequence<GameRobotHP>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__GameRobotHP
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for all robot hp in referee system (V1.6.4 0x0003)

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GameRobotHP {

    // This member is not documented.
    #[allow(missing_docs)]
    pub red_1_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_2_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_3_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_4_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_5_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_7_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_outpost_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_base_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_1_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_2_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_3_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_4_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_5_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_7_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_outpost_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_base_hp: u16,

}



impl Default for GameRobotHP {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__GameRobotHP__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__GameRobotHP__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GameRobotHP {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GameRobotHP__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GameRobotHP__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GameRobotHP__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GameRobotHP {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GameRobotHP where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/GameRobotHP";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__GameRobotHP() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__GameStatus() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__GameStatus__init(msg: *mut GameStatus) -> bool;
    fn fzsd_rm_interfaces__msg__GameStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GameStatus>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__GameStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GameStatus>);
    fn fzsd_rm_interfaces__msg__GameStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GameStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<GameStatus>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__GameStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for referee system (V1.6.4 0x0001)

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GameStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub game_progress: u8,

    /// seconds
    pub stage_remain_time: i32,

}

impl GameStatus {
    /// constants for game progress
    /// 游戏未开始
    pub const NOT_START: u8 = 0;

    /// 准备阶段（机器人自由控制，禁用裁判系统）
    pub const PREPARATION: u8 = 1;

    /// 裁判系统自检阶段（无法控制机器人，并初始化所有裁判系统数据）
    pub const SELF_CHECKING: u8 = 2;

    /// 5秒倒计时阶段（无法控制机器人，启用裁判系统）
    pub const COUNT_DOWN: u8 = 3;

    /// 运行阶段（机器人自由控制，启用裁判系统）
    pub const RUNNING: u8 = 4;

    /// 游戏结束阶段（无法控制机器人，禁用裁判系统）
    pub const GAME_OVER: u8 = 5;

}


impl Default for GameStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__GameStatus__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__GameStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GameStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GameStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GameStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GameStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GameStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GameStatus where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/GameStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__GameStatus() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__GroundRobotPosition() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__GroundRobotPosition__init(msg: *mut GroundRobotPosition) -> bool;
    fn fzsd_rm_interfaces__msg__GroundRobotPosition__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GroundRobotPosition>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__GroundRobotPosition__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GroundRobotPosition>);
    fn fzsd_rm_interfaces__msg__GroundRobotPosition__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GroundRobotPosition>, out_seq: *mut rosidl_runtime_rs::Sequence<GroundRobotPosition>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__GroundRobotPosition
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for RFID detection system (V1.6.4 0x020B)

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GroundRobotPosition {

    // This member is not documented.
    #[allow(missing_docs)]
    pub hero_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub hero_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub engineer_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub engineer_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_3_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_3_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_4_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_4_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_5_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_5_y: f32,

}



impl Default for GroundRobotPosition {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__GroundRobotPosition__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__GroundRobotPosition__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GroundRobotPosition {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GroundRobotPosition__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GroundRobotPosition__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__GroundRobotPosition__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GroundRobotPosition {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GroundRobotPosition where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/GroundRobotPosition";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__GroundRobotPosition() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__RfidStatus() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__RfidStatus__init(msg: *mut RfidStatus) -> bool;
    fn fzsd_rm_interfaces__msg__RfidStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RfidStatus>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__RfidStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RfidStatus>);
    fn fzsd_rm_interfaces__msg__RfidStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RfidStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<RfidStatus>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__RfidStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for RFID detection system (V1.6.4 0x0209)

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RfidStatus {
    /// 己方基地增益点
    pub base_gain_point: bool,

    /// 己方环形高地增益点
    pub circular_highland_gain_point: bool,

    /// 对方环形高地增益点
    pub enemy_circular_highland_gain_point: bool,

    /// 己方 R3/B3 梯形高地增益点
    pub friendly_r3_b3_gain_point: bool,

    /// 对方 R3/B3 梯形高地增益点
    pub enemy_r3_b3_gain_point: bool,

    /// 己方 R4/B4 梯形高地增益点
    pub friendly_r4_b4_gain_point: bool,

    /// 对方 R4/B4 梯形高地增益点
    pub enemy_r4_b4_gain_point: bool,

    /// 己方能量机关激活点
    pub energy_mechanism_gain_point: bool,

    /// 己方飞坡增益点（靠近己方一侧飞坡前）
    pub friendly_fly_ramp_front_gain_point: bool,

    /// 己方飞坡增益点（靠近己方一侧飞坡后）
    pub friendly_fly_ramp_back_gain_point: bool,

    /// 对方飞坡增益点（靠近对方一侧飞坡前）
    pub enemy_fly_ramp_front_gain_point: bool,

    /// 对方飞坡增益点（靠近对方一侧飞坡后）
    pub enemy_fly_ramp_back_gain_point: bool,

    /// 己方前哨站增益点
    pub friendly_outpost_gain_point: bool,

    /// 己方补血点（检测到任一均视为激活）
    pub friendly_healing_point: bool,

    /// 己方哨兵巡逻区
    pub friendly_sentry_patrol_area: bool,

    /// 对方哨兵巡逻区
    pub enemy_sentry_patrol_area: bool,

    /// 己方大资源岛增益点
    pub friendly_big_resource_island: bool,

    /// 对方大资源岛增益点
    pub enemy_big_resource_island: bool,

    /// 己方兑换区
    pub friendly_exchange_area: bool,

    /// 中心增益点 RFID 卡状态（仅 RMUL 适用），1 为已检测到
    pub center_gain_point: bool,

}

impl RfidStatus {
    /// const for RFID status
    /// RFID card not detected
    pub const NOT_DETECTED: bool = false;

    /// RFID card detected
    pub const DETECTED: bool = true;

}


impl Default for RfidStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__RfidStatus__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__RfidStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RfidStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RfidStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RfidStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RfidStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RfidStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RfidStatus where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/RfidStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__RfidStatus() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__RobotStatus() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__RobotStatus__init(msg: *mut RobotStatus) -> bool;
    fn fzsd_rm_interfaces__msg__RobotStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RobotStatus>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__RobotStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RobotStatus>);
    fn fzsd_rm_interfaces__msg__RobotStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RobotStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<RobotStatus>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__RobotStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for referee system

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotStatus {
    /// (V1.6.4 0x0201)
    /// 本机器人 ID
    pub robot_id: u8,

    /// 机器人等级
    pub robot_level: u8,

    /// 机器人当前血量
    pub current_hp: u16,

    /// 机器人血量上限
    pub maximum_hp: u16,

    /// 机器人枪口热量每秒冷却值
    pub shooter_barrel_cooling_value: u16,

    /// 机器人枪口热量上限
    pub shooter_barrel_heat_limit: u16,

    /// (V1.6.4 0x0202)
    /// 第 1 个 17mm 发射机构的枪口热量
    pub shooter_17mm_1_barrel_heat: u16,

    /// (V1.6.4 0x0203)
    /// 本机器人位置 x 坐标，单位：m
    pub robot_pos_x: f32,

    /// 本机器人位置 y 坐标，单位：m
    pub robot_pos_y: f32,

    /// 本机器人测速模块的朝向，单位：度。正北为 0 度
    pub robot_pos_angle: f32,

    /// 当扣血原因为装甲模块被弹丸攻击、受撞击、离线或测速模块离线时，
    /// 数值为装甲模块或测速模块的 ID 编号；
    /// 当其他原因导致扣血时，该数值为 0
    pub armor_id: u8,

    /// 血量变化类型
    pub hp_deduction_reason: u8,

    /// (V1.6.4 0x0208)
    /// 17mm 弹丸剩余发射次数
    pub projectile_allowance_17mm_1: u16,

    /// 剩余金币数量
    pub remaining_gold_coin: u16,

}

impl RobotStatus {
    /// (V1.6.4 0x0206)
    /// const for hp deduction reason
    /// 装甲模块被弹丸攻击导致扣血
    pub const ARMOR_HIT: u8 = 0;

    /// 裁判系统重要模块离线导致扣血
    pub const SYSTEM_OFFLINE: u8 = 1;

    /// 射击初速度超限导致扣血
    pub const OVER_SHOOT_SPEED: u8 = 2;

    /// 枪口热量超限导致扣血
    pub const OVER_HEAT: u8 = 3;

    /// 底盘功率超限导致扣血
    pub const OVER_POWER: u8 = 4;

    /// 装甲模块受到撞击导致扣血
    pub const ARMOR_COLLISION: u8 = 5;

}


impl Default for RobotStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__RobotStatus__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__RobotStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RobotStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RobotStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RobotStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RobotStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RobotStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RobotStatus where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/RobotStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__RobotStatus() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__Models() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__Models__init(msg: *mut Models) -> bool;
    fn fzsd_rm_interfaces__msg__Models__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Models>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__Models__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Models>);
    fn fzsd_rm_interfaces__msg__Models__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Models>, out_seq: *mut rosidl_runtime_rs::Sequence<Models>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__Models
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Models {

    // This member is not documented.
    #[allow(missing_docs)]
    pub chassis: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gimbal: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub shoot: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub arm: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub custom_controller: rosidl_runtime_rs::String,

}



impl Default for Models {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__Models__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__Models__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Models {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__Models__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__Models__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__Models__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Models {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Models where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/Models";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__Models() }
  }
}


#[link(name = "fzsd_rm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__RobotStateInfo() -> *const std::ffi::c_void;
}

#[link(name = "fzsd_rm_interfaces__rosidl_generator_c")]
extern "C" {
    fn fzsd_rm_interfaces__msg__RobotStateInfo__init(msg: *mut RobotStateInfo) -> bool;
    fn fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RobotStateInfo>, size: usize) -> bool;
    fn fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RobotStateInfo>);
    fn fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RobotStateInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<RobotStateInfo>) -> bool;
}

// Corresponds to fzsd_rm_interfaces__msg__RobotStateInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotStateInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub models: super::super::msg::rmw::Models,

}



impl Default for RobotStateInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !fzsd_rm_interfaces__msg__RobotStateInfo__init(&mut msg as *mut _) {
        panic!("Call to fzsd_rm_interfaces__msg__RobotStateInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RobotStateInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RobotStateInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RobotStateInfo where Self: Sized {
  const TYPE_NAME: &'static str = "fzsd_rm_interfaces/msg/RobotStateInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__fzsd_rm_interfaces__msg__RobotStateInfo() }
  }
}


