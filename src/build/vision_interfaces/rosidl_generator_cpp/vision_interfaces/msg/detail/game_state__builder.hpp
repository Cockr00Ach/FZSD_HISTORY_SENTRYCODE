// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from vision_interfaces:msg/GameState.idl
// generated code does not contain a copyright notice

#ifndef VISION_INTERFACES__MSG__DETAIL__GAME_STATE__BUILDER_HPP_
#define VISION_INTERFACES__MSG__DETAIL__GAME_STATE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "vision_interfaces/msg/detail/game_state__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace vision_interfaces
{

namespace msg
{

namespace builder
{

class Init_GameState_is_success_enemypreempt
{
public:
  explicit Init_GameState_is_success_enemypreempt(::vision_interfaces::msg::GameState & msg)
  : msg_(msg)
  {}
  ::vision_interfaces::msg::GameState is_success_enemypreempt(::vision_interfaces::msg::GameState::_is_success_enemypreempt_type arg)
  {
    msg_.is_success_enemypreempt = std::move(arg);
    return std::move(msg_);
  }

private:
  ::vision_interfaces::msg::GameState msg_;
};

class Init_GameState_is_success_ourpreempt
{
public:
  explicit Init_GameState_is_success_ourpreempt(::vision_interfaces::msg::GameState & msg)
  : msg_(msg)
  {}
  Init_GameState_is_success_enemypreempt is_success_ourpreempt(::vision_interfaces::msg::GameState::_is_success_ourpreempt_type arg)
  {
    msg_.is_success_ourpreempt = std::move(arg);
    return Init_GameState_is_success_enemypreempt(msg_);
  }

private:
  ::vision_interfaces::msg::GameState msg_;
};

class Init_GameState_current_state_left_time
{
public:
  explicit Init_GameState_current_state_left_time(::vision_interfaces::msg::GameState & msg)
  : msg_(msg)
  {}
  Init_GameState_is_success_ourpreempt current_state_left_time(::vision_interfaces::msg::GameState::_current_state_left_time_type arg)
  {
    msg_.current_state_left_time = std::move(arg);
    return Init_GameState_is_success_ourpreempt(msg_);
  }

private:
  ::vision_interfaces::msg::GameState msg_;
};

class Init_GameState_game_process
{
public:
  explicit Init_GameState_game_process(::vision_interfaces::msg::GameState & msg)
  : msg_(msg)
  {}
  Init_GameState_current_state_left_time game_process(::vision_interfaces::msg::GameState::_game_process_type arg)
  {
    msg_.game_process = std::move(arg);
    return Init_GameState_current_state_left_time(msg_);
  }

private:
  ::vision_interfaces::msg::GameState msg_;
};

class Init_GameState_blood_warn_state
{
public:
  explicit Init_GameState_blood_warn_state(::vision_interfaces::msg::GameState & msg)
  : msg_(msg)
  {}
  Init_GameState_game_process blood_warn_state(::vision_interfaces::msg::GameState::_blood_warn_state_type arg)
  {
    msg_.blood_warn_state = std::move(arg);
    return Init_GameState_game_process(msg_);
  }

private:
  ::vision_interfaces::msg::GameState msg_;
};

class Init_GameState_current_robot_quantity
{
public:
  Init_GameState_current_robot_quantity()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GameState_blood_warn_state current_robot_quantity(::vision_interfaces::msg::GameState::_current_robot_quantity_type arg)
  {
    msg_.current_robot_quantity = std::move(arg);
    return Init_GameState_blood_warn_state(msg_);
  }

private:
  ::vision_interfaces::msg::GameState msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::vision_interfaces::msg::GameState>()
{
  return vision_interfaces::msg::builder::Init_GameState_current_robot_quantity();
}

}  // namespace vision_interfaces

#endif  // VISION_INTERFACES__MSG__DETAIL__GAME_STATE__BUILDER_HPP_
