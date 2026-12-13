#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RefereeCmd() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__RefereeCmd__init(msg: *mut RefereeCmd) -> bool;
    fn rmoss_interfaces__msg__RefereeCmd__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RefereeCmd>, size: usize) -> bool;
    fn rmoss_interfaces__msg__RefereeCmd__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RefereeCmd>);
    fn rmoss_interfaces__msg__RefereeCmd__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RefereeCmd>, out_seq: *mut rosidl_runtime_rs::Sequence<RefereeCmd>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__RefereeCmd
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for cmd in referee system

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RefereeCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub cmd: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_name: rosidl_runtime_rs::String,

}

impl RefereeCmd {
    /// system cmd: transit to PREPARATION stage
    pub const START_PREPARATION: u8 = 0;

    /// system cmd: transit to SELF_CHECKING stage
    pub const START_SELF_CHECKING: u8 = 1;

    /// system cmd: transit to RUNNING stage
    pub const START_GAME: u8 = 2;

    /// system cmd: transit to GAME_OVER stage
    pub const STOP_GAME: u8 = 3;

    /// control robot cmd: kill robot with robot_name
    pub const KILL_ROBOT: u8 = 4;

    /// control robot cmd: revive robot with robot_name
    pub const REVIVE_ROBOT: u8 = 5;

    /// deprecate constant definition (don't use them)
    pub const PREPARATION: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const SELF_CHECKING: u8 = 1;

}


impl Default for RefereeCmd {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__RefereeCmd__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__RefereeCmd__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RefereeCmd {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RefereeCmd__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RefereeCmd__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RefereeCmd__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RefereeCmd {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RefereeCmd where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/RefereeCmd";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RefereeCmd() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__GameStatus() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__GameStatus__init(msg: *mut GameStatus) -> bool;
    fn rmoss_interfaces__msg__GameStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GameStatus>, size: usize) -> bool;
    fn rmoss_interfaces__msg__GameStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GameStatus>);
    fn rmoss_interfaces__msg__GameStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GameStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<GameStatus>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__GameStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for referee system
/// game status

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GameStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: u8,

    /// game time
    /// seconds
    pub total_time: i32,

    /// seconds
    pub current_time: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: u8,

}

impl GameStatus {
    /// preparation stage (free control for robot, disable referee system)
    pub const PREPARATION: u8 = 0;

    /// referee system self-checking stage (unable to control robot, and
    /// initialize all referee system data).
    pub const SELF_CHECKING: u8 = 1;

    /// running stage (free control for robot, enable referee system)
    pub const RUNNING: u8 = 2;

    /// game over stage (unable to control robot, disable referee system)
    pub const GAME_OVER: u8 = 3;

    /// game result
    pub const DRAW: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const RED_WIN: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const BLUE_WIN: u8 = 2;

}


impl Default for GameStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__GameStatus__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__GameStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GameStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__GameStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__GameStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__GameStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GameStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GameStatus where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/GameStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__GameStatus() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RobotStatus() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__RobotStatus__init(msg: *mut RobotStatus) -> bool;
    fn rmoss_interfaces__msg__RobotStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RobotStatus>, size: usize) -> bool;
    fn rmoss_interfaces__msg__RobotStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RobotStatus>);
    fn rmoss_interfaces__msg__RobotStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RobotStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<RobotStatus>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__RobotStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for robot status in referee system

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub level: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub remain_hp: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub max_hp: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub total_projectiles: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub used_projectiles: i32,

    /// only for referee system
    pub hit_projectiles: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gt_tf: geometry_msgs::msg::rmw::Transform,

}



impl Default for RobotStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__RobotStatus__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__RobotStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RobotStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RobotStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RobotStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RobotStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RobotStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RobotStatus where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/RobotStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RobotStatus() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RfidStatus() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__RfidStatus__init(msg: *mut RfidStatus) -> bool;
    fn rmoss_interfaces__msg__RfidStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RfidStatus>, size: usize) -> bool;
    fn rmoss_interfaces__msg__RfidStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RfidStatus>);
    fn rmoss_interfaces__msg__RfidStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RfidStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<RfidStatus>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__RfidStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RfidStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub supplier_area_is_triggered: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub center_area_is_triggered: bool,

}



impl Default for RfidStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__RfidStatus__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__RfidStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RfidStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RfidStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RfidStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RfidStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RfidStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RfidStatus where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/RfidStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RfidStatus() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RfidStatusArray() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__RfidStatusArray__init(msg: *mut RfidStatusArray) -> bool;
    fn rmoss_interfaces__msg__RfidStatusArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RfidStatusArray>, size: usize) -> bool;
    fn rmoss_interfaces__msg__RfidStatusArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RfidStatusArray>);
    fn rmoss_interfaces__msg__RfidStatusArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RfidStatusArray>, out_seq: *mut rosidl_runtime_rs::Sequence<RfidStatusArray>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__RfidStatusArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RfidStatusArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_rfid_status: rosidl_runtime_rs::Sequence<super::super::msg::rmw::RfidStatus>,

}



impl Default for RfidStatusArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__RfidStatusArray__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__RfidStatusArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RfidStatusArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RfidStatusArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RfidStatusArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__RfidStatusArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RfidStatusArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RfidStatusArray where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/RfidStatusArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__RfidStatusArray() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__ExchangeAmmon() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__ExchangeAmmon__init(msg: *mut ExchangeAmmon) -> bool;
    fn rmoss_interfaces__msg__ExchangeAmmon__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon>, size: usize) -> bool;
    fn rmoss_interfaces__msg__ExchangeAmmon__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon>);
    fn rmoss_interfaces__msg__ExchangeAmmon__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ExchangeAmmon>, out_seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__ExchangeAmmon
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExchangeAmmon {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ammo_request: u8,

}



impl Default for ExchangeAmmon {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__ExchangeAmmon__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__ExchangeAmmon__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ExchangeAmmon {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ExchangeAmmon__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ExchangeAmmon__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ExchangeAmmon__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ExchangeAmmon {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ExchangeAmmon where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/ExchangeAmmon";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__ExchangeAmmon() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__Gimbal() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__Gimbal__init(msg: *mut Gimbal) -> bool;
    fn rmoss_interfaces__msg__Gimbal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Gimbal>, size: usize) -> bool;
    fn rmoss_interfaces__msg__Gimbal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Gimbal>);
    fn rmoss_interfaces__msg__Gimbal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Gimbal>, out_seq: *mut rosidl_runtime_rs::Sequence<Gimbal>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__Gimbal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// msg for Gimbal, pitch and yaw.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Gimbal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub yaw: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub pitch: f32,

}



impl Default for Gimbal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__Gimbal__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__Gimbal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Gimbal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__Gimbal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__Gimbal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__Gimbal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Gimbal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Gimbal where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/Gimbal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__Gimbal() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__GimbalCmd() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__GimbalCmd__init(msg: *mut GimbalCmd) -> bool;
    fn rmoss_interfaces__msg__GimbalCmd__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GimbalCmd>, size: usize) -> bool;
    fn rmoss_interfaces__msg__GimbalCmd__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GimbalCmd>);
    fn rmoss_interfaces__msg__GimbalCmd__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GimbalCmd>, out_seq: *mut rosidl_runtime_rs::Sequence<GimbalCmd>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__GimbalCmd
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// cmd msg for controlling gimbal
/// id of task

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GimbalCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tid: u8,

    /// control type
    pub yaw_type: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub pitch_type: u8,

    /// control dada
    pub position: super::super::msg::rmw::Gimbal,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: super::super::msg::rmw::Gimbal,

}

impl GimbalCmd {
    /// constants for control type
    /// position control, set position by absolute angle
    pub const ABSOLUTE_ANGLE: u8 = 1;

    /// position control, set position by relative angle
    pub const RELATIVE_ANGLE: u8 = 2;

    /// velocity control, set velocity
    pub const VELOCITY: u8 = 3;

    /// follow chassis, only used by yaw_type.
    pub const FOLLOW_CHASSIS: u8 = 4;

}


impl Default for GimbalCmd {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__GimbalCmd__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__GimbalCmd__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GimbalCmd {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__GimbalCmd__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__GimbalCmd__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__GimbalCmd__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GimbalCmd {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GimbalCmd where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/GimbalCmd";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__GimbalCmd() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__ShootCmd() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__ShootCmd__init(msg: *mut ShootCmd) -> bool;
    fn rmoss_interfaces__msg__ShootCmd__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShootCmd>, size: usize) -> bool;
    fn rmoss_interfaces__msg__ShootCmd__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShootCmd>);
    fn rmoss_interfaces__msg__ShootCmd__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShootCmd>, out_seq: *mut rosidl_runtime_rs::Sequence<ShootCmd>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__ShootCmd
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// cmd msg for shooter
/// id of task

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShootCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tid: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: u8,

    /// control data
    pub projectile_num: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub projectile_velocity: f32,

}



impl Default for ShootCmd {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__ShootCmd__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__ShootCmd__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShootCmd {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ShootCmd__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ShootCmd__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ShootCmd__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShootCmd {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShootCmd where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/ShootCmd";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__ShootCmd() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__ChassisCmd() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__msg__ChassisCmd__init(msg: *mut ChassisCmd) -> bool;
    fn rmoss_interfaces__msg__ChassisCmd__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ChassisCmd>, size: usize) -> bool;
    fn rmoss_interfaces__msg__ChassisCmd__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ChassisCmd>);
    fn rmoss_interfaces__msg__ChassisCmd__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ChassisCmd>, out_seq: *mut rosidl_runtime_rs::Sequence<ChassisCmd>) -> bool;
}

// Corresponds to rmoss_interfaces__msg__ChassisCmd
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// cmd msg for controlling chassis
/// id of task

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ChassisCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tid: u8,

    /// control type
    pub type_: u8,

    /// control data
    pub pose: geometry_msgs::msg::rmw::Pose,


    // This member is not documented.
    #[allow(missing_docs)]
    pub twist: geometry_msgs::msg::rmw::Twist,


    // This member is not documented.
    #[allow(missing_docs)]
    pub accel: geometry_msgs::msg::rmw::Accel,

}

impl ChassisCmd {
    /// constants for control type
    /// velocity control, (vx,vy,w) in chassis frame.
    pub const VELOCITY: u8 = 1;

    /// velocity control, follow gimbal's yaw stick automatically,
    /// (vx,vy) in gimbal's yaw frame.
    pub const FOLLOW_GIMBAL: u8 = 2;

    /// velocity control, swing around gimbal's yaw automatically,
    /// (vx,vy) in gimbal's yaw frame.
    pub const SWING: u8 = 3;

    /// velocity control, spin at an angular velocity automatically,
    /// (vx,vy) in gimbal's yaw frame.
    pub const SPIN: u8 = 4;

}


impl Default for ChassisCmd {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__msg__ChassisCmd__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__msg__ChassisCmd__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ChassisCmd {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ChassisCmd__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ChassisCmd__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__msg__ChassisCmd__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ChassisCmd {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ChassisCmd where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/msg/ChassisCmd";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__msg__ChassisCmd() }
  }
}


